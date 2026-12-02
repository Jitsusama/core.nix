"""The web-design skill's orphans probe, held to its cases in Chromium.

Each case sets a small paragraph or heading in a phone's 390 px window and
runs skill/orphans.js on it as a site's gate does, reading the line it
answers. Its words are boxes of a fixed width, four to a 300 px line, so
the boxed cases wrap where they mean to whatever face the sandbox draws
them in; a case set in plain words wraps only where it's short of a line.
The cases come from a site's gate as it read its pages on 30 November 2026:
a keycap beside the field it submits, a link drawn as a column of two
pieces, and a long code word broken across lines, each read as a word alone
when none was. The probe's path comes from WEB_SKILL, as the check running
this sets it, and its browser and tab from probe_browser.py, loaded as a
plugin, the tab set to a phone's width.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from playwright.sync_api import Page, ViewportSize

PROBE = (Path(os.environ["WEB_SKILL"]) / "orphans.js").read_text()
PHONE: ViewportSize = {"width": 390, "height": 844}
ORIGIN = "http://orphans.test/"
STYLE = (
    "body { margin: 0; font: 16px serif; } main { width: 300px; } "
    "ul { margin: 0; padding: 0; list-style: none; } "
    ".w { display: inline-block; width: 64px; } .wide { width: 140px; } "
    ".sr { position: absolute; width: 1px; height: 1px; overflow: hidden; "
    "clip-path: inset(50%); white-space: nowrap; } "
    ".ear { display: inline-block; width: 1px; overflow: hidden; white-space: nowrap; "
    "vertical-align: top; }"
)
FIVE = ("Four", "words", "sit", "here", "alone")


def row(*words: str) -> str:
    """Set `words` as boxes of a fixed width, so four of them fill a line."""
    return " ".join(f'<span class="w">{word}</span>' for word in words)


def probed(tab: Page, body: str, *, outside: str = "") -> list[str]:
    """Open `body` in a page's main, after `outside`, at a phone's width; give the answer."""
    tab.set_viewport_size(PHONE)
    page = (
        f"<!doctype html><head><style>{STYLE}</style></head>"
        f"<body>{outside}<main>{body}</main></body>"
    )
    sent = "text/html; charset=utf-8"
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    found = tab.evaluate(PROBE)
    assert isinstance(found, list), f"the probe answered {found!r}, not a list of lines"
    return [str(line) for line in found]


def named(tab: Page, body: str, word: str, *, outside: str = "") -> str:
    """Give the one line the probe answers for `body`, naming `word` alone first."""
    found = probed(tab, body, outside=outside)
    assert len(found) == 1, f"one line naming {word!r} was wanted, and the probe said {found}"
    assert f'first "{word}"' in found[0], found
    return found[0]


def test_a_long_word_is_quoted_short_in_whole_characters(tab: Page) -> None:
    """A word past 40 characters drawn from two units each is cut between characters.

    One letter of one unit opens it, so a cut at 40 units would halve a character.
    """
    wide = "a" + "\U0001d431" * 45
    line = named(tab, f'<p>{row(*FIVE[:4])} <span class="w wide">{wide}</span></p>', wide[:40])
    # Half a character drawn from two units can't be written as UTF-8.
    assert line.encode("utf-8", "replace") == line.encode("utf-8", "surrogatepass"), line


def test_a_long_word_is_quoted_short_with_each_letters_accent(tab: Page) -> None:
    """A cut at 40 characters keeps the 40th letter's combining accent with it."""
    wide = "a" * 39 + "e\u0301" + "b" * 5
    named(tab, f'<p>{row(*FIVE[:4])} <span class="w wide">{wide}</span></p>', wide[:41])


def test_marks_piled_on_one_letter_cant_stretch_the_quote(tab: Page) -> None:
    """A character keeps at most eight code points, so its marks can't run on."""
    wide = "a" + "\u0301" * 50 + "b" * 5
    named(tab, f'<p>{row(*FIVE[:4])} <span class="w wide">{wide}</span></p>', wide[:8] + "bbbbb")


def test_an_emoji_joined_from_several_is_quoted_whole(tab: Page) -> None:
    """The joiner between an emoji's pieces stays, so the quote draws one emoji."""
    coder = "\U0001f469\u200d\U0001f4bb"
    named(tab, f'<p>{row(*FIVE[:4])} <span class="w">{coder}</span></p>', coder)


def test_only_mains_blocks_and_the_top_headings_are_judged(tab: Page) -> None:
    """A paragraph outside main is the page's furniture; an h1 or h2 anywhere is read.

    Each is set as wide as main, so it wraps there as it would inside.
    """
    assert probed(tab, "", outside=f'<p style="width: 300px">{row(*FIVE)}</p>') == []
    named(tab, "", "alone", outside=f'<h2 style="width: 300px">{row(*FIVE)}</h2>')


def test_a_block_waiting_at_no_opacity_to_fade_in_is_judged(tab: Page) -> None:
    """A section set at opacity 0 until it scrolls in is already laid out where it lands."""
    named(tab, f'<section style="opacity: 0"><p>{row(*FIVE)}</p></section>', "alone")
    named(tab, f'<p style="opacity: 0">{row(*FIVE)}</p>', "alone")


def test_words_all_waiting_inside_a_block_to_fade_in_are_judged(tab: Page) -> None:
    """A reveal wrapped inside the block, or set word by word, lands where it's laid out."""
    named(tab, f'<p><span style="opacity: 0">{row(*FIVE)}</span></p>', "alone")
    each = " ".join(f'<span class="w" style="opacity: 0">{word}</span>' for word in FIVE)
    named(tab, f"<p>{each}</p>", "alone")


def test_hidden_words_beside_a_fade_in_draw_nothing_now(tab: Page) -> None:
    """A word hidden, or kept for a screen reader, isn't drawn; the reveal beside it is judged."""
    each = " ".join(f'<span class="w" style="opacity: 0">{word}</span>' for word in FIVE)
    for hidden in (
        '<span style="display: none">hint</span>',
        '<span style="visibility: hidden">hint</span>',
        '<span class="sr">hint</span>',
    ):
        named(tab, f"<p>{each}{hidden}</p>", "alone")


def test_a_box_drawn_as_its_children_alone_fades_nothing(tab: Page) -> None:
    """Opacity on a display: contents element draws no box, so its words are seen."""
    ghost = '<span style="display: contents; opacity: 0">ghost</span>'
    assert probed(tab, f"<p>{row(*FIVE[:4])} {row('alone')} {ghost}</p>") == []


def test_a_paragraph_wrapping_onto_one_word_is_named(tab: Page) -> None:
    """A paragraph wrapping onto a last line of one word is named, with the word."""
    line = named(tab, f"<p>{row(*FIVE)}</p>", "alone")
    assert line.startswith("1 block(s) end on a line holding one word alone,"), line


def test_each_block_ending_alone_is_counted_once(tab: Page) -> None:
    """Two blocks alone count two; a block with two runs alone counts one."""
    line = named(tab, f"<p>{row(*FIVE)}</p><p>{row(*FIVE)}</p>", "alone")
    assert line.startswith("2 block(s) end"), line
    line = named(tab, f"<p>{row(*FIVE)}<br>{row(*FIVE)}</p>", "alone")
    assert line.startswith("1 block(s) end"), line


def test_a_count_past_sixty_is_said_as_a_floor(tab: Page) -> None:
    """The walk stops past 60 blocks, so the count it gives is the least there are."""
    line = named(tab, f"<p>{row(*FIVE)}</p>" * 62, "alone")
    assert line.startswith("at least 61 block(s) end"), line


def test_a_heading_ending_on_one_word_is_counted_as_one(tab: Page) -> None:
    """A heading left on one word is counted among the headings."""
    assert ", 1 of them heading(s)," in named(tab, f"<h2>{row(*FIVE)}</h2>", "alone")


def test_a_list_items_words_in_a_box_of_their_own_are_judged(tab: Page) -> None:
    """A list item setting its words in a div is judged by them, not skipped."""
    assert "ending li" in named(tab, f"<ul><li><div>{row(*FIVE)}</div></li></ul>", "alone")


def test_two_words_on_the_last_line_pass(tab: Page) -> None:
    """A last line holding two words keeps each other company."""
    assert probed(tab, f"<p>{row('Six', 'words', 'sit', 'here', 'two', 'more')}</p>") == []


def test_the_last_words_tied_together_pass(tab: Page) -> None:
    """Tying the last two words, as the probe's remedy asks, takes the alone word off its line.

    The words here are boxes, which a no-break space can't hold together, so
    white-space: nowrap ties them as the space ties words of text. It holds
    the probe to reading a tie as Chromium draws it, not to finding one.
    """
    tied = f'<span style="white-space: nowrap">{row("here", "alone")}</span>'
    assert probed(tab, f"<p>{row(*FIVE[:3])} {tied}</p>") == []


def test_words_tied_with_a_no_break_space_are_two_words(tab: Page) -> None:
    """The no-break space the remedy names parts two words on the last line, so they pass."""
    tied = '<span class="w wide">here&nbsp;alone</span>'
    assert probed(tab, f"<p>{row(*FIVE[:3])} {tied}</p>") == []


def test_a_block_of_fewer_than_four_words_isnt_judged(tab: Page) -> None:
    """Three words, the last wrapped alone, are too few to balance."""
    wide = " ".join(f'<span class="w wide">{word}</span>' for word in ("Three", "wide", "alone"))
    assert probed(tab, f"<p>{wide}</p>") == []


def test_a_line_ended_by_force_isnt_judged_as_a_wrap(tab: Page) -> None:
    """A word after a line break can't be balanced."""
    assert probed(tab, "<p>With thanks to all who helped,<br>Joel</p>") == []


def test_a_run_ending_before_a_forced_break_is_judged(tab: Page) -> None:
    """The words before a line break are a run of their own, and can end alone."""
    named(tab, f"<p>{row(*FIVE)}<br>{row('Next', 'line')}</p>", "alone")


def test_a_line_break_not_drawn_at_this_width_ends_no_run(tab: Page) -> None:
    """A heading's break hidden on a phone leaves one run, judged whole."""
    hidden = '<br style="display: none">'
    named(tab, f"<h2>{row(*FIVE[:2])} {hidden}{row(*FIVE[2:])}</h2>", "alone")


def test_a_box_between_words_ends_the_run_though_it_holds_none(tab: Page) -> None:
    """A nested block passed over, or an empty one, still parts the words around it."""
    for between in ("<h3>A heading</h3>", "<p>Nested words</p>", "<pre>kept</pre>", "<div></div>"):
        body = f"<ul><li>{row(*FIVE[:4])}{between}{row('alone')}</li></ul>"
        assert probed(tab, body) == [], between


def test_code_and_its_full_stop_are_one_word(tab: Page) -> None:
    """Code and the stop after it strand together, named as one word."""
    body = f'<p>{row(*FIVE[:4])} <span class="w"><code>name</code>.</span></p>'
    named(tab, body, "name.")


def test_the_tail_of_a_word_broken_across_lines_isnt_alone(tab: Page) -> None:
    """A code word too long for its line ends where it was broken, not alone.

    The site's sandbox names, broken anywhere to fit a phone, read as words
    stranded on 30 November 2026.
    """
    long = "p-1234/alice/web" + "b" * 40
    body = f'<p style="overflow-wrap: anywhere">Read the sandbox name as <code>{long}</code></p>'
    assert probed(tab, body) == []


def test_a_word_of_letters_wider_than_its_line_isnt_read_as_hyphenated(tab: Page) -> None:
    """Under hyphens: auto, a word too wide for any line was broken to fit, not hyphenated.

    A site's kit sets hyphens: auto at a phone's width. Whether the sandbox's
    browser can hyphenate isn't known, so only a word no hyphen could fit is set.
    """
    style = "hyphens: auto; overflow-wrap: anywhere"
    body = f'<p style="{style}">{row(*FIVE[:3])} <span id="long">{"a" * 80}</span></p>'
    assert probed(tab, body) == []
    lines = tab.evaluate("document.getElementById('long').getClientRects().length")
    assert lines > 1, f"the word was meant to break across lines, and drew {lines} box(es)"


def broken(tab: Page, room: int) -> None:
    """Hold the case's word, `#cut`, to its premise: drawn on two lines, in `room` px or less."""
    rects = tab.evaluate(
        "[...document.getElementById('cut').getClientRects()].map((rect) => rect.width)"
    )
    assert len(rects) > 1, f"the word was meant to break across lines, and drew {len(rects)}"
    assert sum(rects) <= room, f"the word was meant to fit {room} px, and drew {sum(rects)} px"


def test_a_dashed_word_broken_past_its_dash_isnt_alone(tab: Page) -> None:
    """A word broken anywhere after its dash is a broken word, not one wrapped at the dash."""
    cut = f'<code id="cut">ab-{"c" * 20}</code>'
    assert probed(tab, f'<p style="word-break: break-all">{row(*FIVE[:3])} {cut}</p>') == []
    broken(tab, 300)


def test_a_word_of_letters_broken_at_any_letter_isnt_read_as_hyphenated(tab: Page) -> None:
    """Under hyphens: auto, a word that fits its line was still cut where any break is allowed."""
    word = f'<span id="cut">{"a" * 20}</span>'
    for cut in ("word-break: break-all", "line-break: anywhere"):
        body = f'<p style="hyphens: auto; {cut}">{row(*FIVE[:3])} {word}</p>'
        assert probed(tab, body) == [], cut
        broken(tab, 300)


def test_what_a_word_wrapped_at_its_dash_leaves_on_the_last_line_is_alone(tab: Page) -> None:
    """A hyphen is where a line may wrap, so what follows it reads alone, hyphenated or not."""
    for style in ("", "hyphens: auto"):
        body = f'<p style="{style}">{row(*FIVE[:3])} ab-cdefghijklmnopqrstuvw</p>'
        named(tab, body, "cdefghijklmnopqrstuvw")


def test_what_follows_a_dash_ending_its_text_is_alone_when_wrapped_there(tab: Page) -> None:
    """A dash ending one piece of text, before an element's, is still where the line wrapped."""
    named(tab, f"<p>{row(*FIVE[:3])} ab-<b>cdefghijklmnopqrstuvw</b></p>", "cdefghijklmnopqrstuvw")


def test_what_a_linked_word_wrapped_at_its_dash_leaves_keeps_its_stop(tab: Page) -> None:
    """A link's dash tail and the full stop after the link strand as one word."""
    body = f'<p>{row(*FIVE[:3])} <a href="#">ab-cdefghijklmnopqrstuvw</a>.</p>'
    named(tab, body, "cdefghijklmnopqrstuvw.")


def test_what_a_word_wrapped_at_its_soft_hyphen_leaves_is_alone(tab: Page) -> None:
    """A soft hyphen is a hyphen once the line wraps there."""
    named(tab, f"<p>{row(*FIVE[:3])} ab\u00adcdefghijklmnopqrstuvw</p>", "cdefghijklmnopqrstuvw")


def test_a_flex_childs_piece_is_judged_alone(tab: Page) -> None:
    """A link drawn as a column judges each piece as a block of its own.

    A /how/ row's state, drawn under its description, read as its one word
    alone on 30 November 2026. The piece a column ends on is still judged.
    """
    column = '<ul><li><a href="#" style="display: flex; flex-direction: column">{}</a></li></ul>'
    six = row("The", "server", "holds", "every", "record", "kept")
    assert probed(tab, column.format(f"<span>{six}</span> <span>weaker</span>")) == []
    named(tab, column.format(f"<span>The state</span> <span>{row(*FIVE)}</span>"), "alone")
    inline = column.replace("display: flex", "display: inline-flex")
    assert probed(tab, inline.format(f"<span>{six}</span> <span>weaker</span>")) == []
    named(tab, inline.format(f"<span>The state</span> <span>{row(*FIVE)}</span>"), "alone")


def test_an_inline_flex_box_is_drawn_in_its_line(tab: Page) -> None:
    """An inline flex box on one line wraps as one unit with the words of its run.

    A link or button drawn inline-flex, its label in a span, is read in the run it sits in,
    so the word left alone after it, or in it, is named.
    """
    pill = '<span style="display: inline-flex"><span>new</span></span>'
    assert probed(tab, f"<p>{row('One', 'two', 'three', 'four', 'five')} {pill}</p>") == []
    wide = '<span style="display: inline-flex"><span class="w">new</span></span>'
    named(tab, f"<p>{row('One', 'two', 'three')} {wide} {row('alone')}</p>", "alone")
    button = '<button style="display: inline-flex"><span>alone</span></button>'
    named(tab, f"<p>{row(*FIVE[:4])} {button}</p>", "alone")


def test_a_named_picture_or_field_in_an_inline_flex_box_keeps_a_word_company(tab: Page) -> None:
    """An icon or a field set in an inline flex box to centre it is still drawn beside."""
    flex = '<span style="display: inline-flex">{}</span>'
    done = '<svg role="img" aria-label="Done" width="16" height="16"></svg>'
    assert probed(tab, f"<p>{row(*FIVE)} {flex.format(done)}</p>") == []
    field = '<input aria-label="Name" style="width: 120px">'
    assert probed(tab, f"<p>{row(*FIVE)} {flex.format(field)}</p>") == []


def test_an_inline_flex_box_showing_no_words_is_no_company(tab: Page) -> None:
    """A link's marker of a hidden icon and a screen reader's words draws no word beside."""
    icon = '<svg aria-hidden="true" width="16" height="16"></svg>'
    marker = f'<span style="display: inline-flex">{icon}<span class="sr">opens a tab</span></span>'
    named(tab, f"<p>{row(*FIVE)} {marker}</p>", "alone")


def test_what_is_taken_out_of_the_flow_parts_no_run(tab: Page) -> None:
    """A float or a screen reader's words between two words leave one run, judged whole."""
    badge = '<span style="float: right">badge</span>'
    named(tab, f"<p>{row(*FIVE[:4])}{badge} {row('alone')}</p>", "alone")
    ear = '<span class="sr"> and the whole</span>'
    named(tab, f"<p>{row(*FIVE[:4])}{ear} {row('alone')}</p>", "alone")


def test_a_field_on_the_last_line_keeps_its_words_company(tab: Page) -> None:
    """A keycap beside the field it submits isn't alone."""
    field = '<input aria-label="Name" style="width: 120px">'
    assert probed(tab, f"<p>{row(*FIVE[:4])} {field} <kbd>↵</kbd></p>") == []


def test_an_empty_box_or_a_hidden_picture_on_the_last_line_is_no_company(tab: Page) -> None:
    """A blank inline box or a picture hidden from the ear keeps no word company."""
    blank = '<span style="display: inline-block; width: 120px"></span>'
    named(tab, f"<p>{row(*FIVE[:4])} {blank} <kbd>↵</kbd></p>", "↵")
    mark = '<svg aria-hidden="true" role="img" aria-label="Done" width="16" height="16"></svg>'
    named(tab, f"<p>{row(*FIVE)}{mark}</p>", "alone")


def test_a_button_holding_the_word_alone_is_no_company(tab: Page) -> None:
    """A button keeps the words beside it company, never the word it holds."""
    named(tab, f"<p>{row(*FIVE[:4])} <button>alone</button></p>", "alone")
    named(tab, f"<p>{row(*FIVE[:4])} <button>alone</button>.</p>", "alone.")


def test_a_block_set_inline_is_read_in_its_parents_lines(tab: Page) -> None:
    """A paragraph set inline is read in the judged item it's drawn in."""
    item = '<ul style="padding: 0; list-style: none"><li>'
    inline = f'<p style="display: inline">{row(*FIVE)}</p>'
    line = named(tab, f"{item}{inline}</li></ul>", "alone")
    assert line.startswith("1 block(s)"), line
    assert "ending li" in line, line
    after = row("and", "more")
    assert probed(tab, f"{item}{inline} {after}</li></ul>") == []
    held = f'<p style="display: contents"><span>{row(*FIVE)}</span></p>'
    line = named(tab, f'<ul><li style="display: flex">{held}</li></ul>', "alone")
    assert line.startswith("1 block(s)"), line
    assert "ending li" in line, line


def test_a_block_set_inline_with_no_judged_parent_is_read_in_its_own_lines(tab: Page) -> None:
    """A paragraph set inline, or as its contents, in a plain box is read alone."""
    for display in ("inline", "contents"):
        line = named(tab, f'<div><p style="display: {display}">{row(*FIVE)}</p></div>', "alone")
        assert line.startswith("1 block(s)"), line
        assert "ending p" in line, line


def test_what_a_plain_box_draws_after_an_inline_block_keeps_it_company(tab: Page) -> None:
    """A run-in paragraph shares its last line with the words its box draws after it."""
    inline = f'<p style="display: inline">{row(*FIVE)}</p>'
    assert probed(tab, f"<div>{inline} {row('and', 'more')}</div>") == []
    assert probed(tab, f"<div>{inline} and more</div>") == []


def test_an_inline_block_in_a_box_out_of_the_flow_is_read_alone(tab: Page) -> None:
    """The item's walk skips a box set absolutely or floated, so the paragraph reads itself."""
    inline = f'<p style="display: inline">{row(*FIVE)}</p>'
    for apart in ("position: absolute", "float: left"):
        box = f'<div style="{apart}; width: 300px">{inline}</div>'
        line = named(tab, f"<ul><li>Intro {box}</li></ul>", "alone")
        assert "ending p" in line, line


def test_a_judged_box_set_inline_block_beside_a_word_keeps_it_company(tab: Page) -> None:
    """A heading drawn inline-block on an item's last line is read alone, but drawn beside."""
    heading = '<h3 style="display: inline-block; margin: 0">New</h3>'
    assert probed(tab, f"<ul><li>{row(*FIVE)} {heading}</li></ul>") == []


def test_what_a_plain_box_draws_elsewhere_keeps_an_inline_block_no_company(tab: Page) -> None:
    """The box's words on another line, or for the ear alone, leave the last word alone."""
    inline = f'<p style="display: inline">{row(*FIVE)}</p>'
    named(tab, f"<div>Intro<br>{inline}</div>", "alone")
    named(tab, f'<div>{inline}<span class="sr"> and more</span></div>', "alone")


def test_a_field_a_plain_box_draws_after_an_inline_block_keeps_it_company(tab: Page) -> None:
    """A field drawn after a run-in paragraph, outside it, shares its last line."""
    inline = f'<p style="display: inline">{row(*FIVE)}</p>'
    field = '<input aria-label="Name" style="width: 120px">'
    assert probed(tab, f"<div>{inline} {field}</div>") == []


def test_a_box_of_its_own_inside_an_inline_block_keeps_its_fields_company(tab: Page) -> None:
    """A block inside a paragraph set as its contents draws its own lines, field and all."""
    field = '<input aria-label="Name" style="width: 120px">'
    words = f"{row(*FIVE[:4])} {field} <kbd>↵</kbd>"
    own = f'<p style="display: contents"><span style="display: block">{words}</span></p>'
    assert probed(tab, f"<div>{own}</div>") == []
    piece = f'<p style="display: contents"><span>{words}</span></p>'
    assert probed(tab, f'<div style="display: flex">{piece}</div>') == []


def test_a_field_fading_in_with_its_inline_block_keeps_company(tab: Page) -> None:
    """A run-in paragraph waiting at 0 to fade in is judged as drawn, its field with it."""
    field = '<input aria-label="Name" style="width: 120px">'
    inline = f'<p style="display: inline; opacity: 0">{row(*FIVE[:4])} {field} <kbd>↵</kbd></p>'
    assert probed(tab, f"<div>{inline}</div>") == []


def test_each_judged_block_in_main_is_read(tab: Page) -> None:
    """A heading, caption, definition or quote in main is judged as a paragraph is."""
    for tag, around in (("h3", ""), ("h4", ""), ("blockquote", ""), ("figcaption", "figure")):
        block = f"<{tag} style='margin: 0'>{row(*FIVE)}</{tag}>"
        body = f"<{around} style='margin: 0'>{block}</{around}>" if around else block
        assert f"ending {tag}" in named(tab, body, "alone")
    definition = f"<dl><dt>Term</dt><dd style='margin: 0'>{row(*FIVE)}</dd></dl>"
    assert "ending dd" in named(tab, definition, "alone")


def test_only_a_named_picture_keeps_a_word_company(tab: Page) -> None:
    """A drawing with no name is ornament; one named is something to read."""
    named(tab, f'<p>{row(*FIVE)} <svg width="16" height="16"></svg></p>', "alone")
    done = '<svg role="img" aria-label="Done" width="16" height="16"></svg>'
    assert probed(tab, f"<p>{row(*FIVE)} {done}</p>") == []


def test_a_picture_or_words_set_as_a_block_in_an_inline_block_keep_a_word_company(
    tab: Page,
) -> None:
    """What an inline block holds is drawn in its line, as one unit, a block inside it too."""
    done = '<svg role="img" aria-label="Done" width="16" height="16" style="display: block"></svg>'
    unit = '<span style="display: inline-block">{}</span>'
    assert probed(tab, f"<p>{row(*FIVE)} {unit.format(done)}</p>") == []
    new = '<span style="display: block">New</span>'
    assert probed(tab, f"<p>{row(*FIVE)} {unit.format(new)}</p>") == []


def test_what_an_inline_block_or_table_holds_at_any_depth_is_drawn_in_its_line(tab: Page) -> None:
    """A block two deep in an inline block, or an inline table's cell, sits beside the word."""
    block = '<span style="display: block">{}</span>'
    deep = f'<span style="display: inline-block">{block.format(block.format("New"))}</span>'
    assert probed(tab, f"<p>{row(*FIVE)} {deep}</p>") == []
    table = '<table style="display: inline-table"><tr><td>New</td></tr></table>'
    assert probed(tab, f"<ul><li>{row(*FIVE)} {table}</li></ul>") == []


def test_an_inline_box_drawn_on_two_lines_draws_lines_of_its_own(tab: Page) -> None:
    """A column of two equal pieces, or two blocks stacked in an inline block, joins no run.

    A /how/ row's state under its name read as one word alone when the column joined the
    item's run; a lone word in the first of two stacked blocks went unnamed.
    """
    for display in ("inline-flex", "inline-grid"):
        column = f'<a href="#" style="display: {display}; flex-direction: column">'
        pieces = f"{column}<span>Two</span><span>weaker</span></a>"
        assert probed(tab, f"<ul><li>{row(*FIVE[:4])} {pieces}</li></ul>") == [], display
    block = '<span style="display: block">{}</span>'
    stacked = block.format(row(*FIVE)) + block.format(row("and", "more", "words", "here"))
    named(tab, f'<p>Intro <span style="display: inline-block">{stacked}</span></p>', "alone")
    # Every word waiting to fade in, as a word-by-word reveal sets them, is judged where it lands.
    fading = stacked.replace('class="w"', 'class="w" style="opacity: 0"')
    intro = '<span style="opacity: 0">Intro</span>'
    unit = f'<span style="display: inline-block">{fading}</span>'
    named(tab, f"<p>{intro} {unit}</p>", "alone")


def test_a_pill_keeps_its_run_whatever_it_holds_out_of_a_readers_sight(tab: Page) -> None:
    """A one-line pill holding words a reader doesn't see in its line sits in its run as one unit.

    Words for a screen reader, hidden, or set out of the flow as a tip draw no line of the
    pill's; nor does a piece set hidden or at no opacity under its words in a column, which
    takes room, nor words clipped away in the flow that wrap one to a line.
    """
    pill = '<span style="display: inline-flex{}"><span class="w">new</span>{}</span>'
    clipped = '<span style="clip-path: inset(50%); width: 1px">opens in a new tab</span>'
    for shape, unseen in (
        ("", '<span class="sr">opens a tab</span>'),
        ("", clipped),
        ("; flex-direction: column", '<span style="opacity: 0">soon</span>'),
        ("", "<span hidden>soon</span>"),
        ("", '<span style="position: absolute; top: 6em">opens soon</span>'),
        ("; flex-direction: column", '<span style="visibility: hidden">soon</span>'),
    ):
        body = f"<p>{row('One', 'two', 'three')} {pill.format(shape, unseen)} {row('alone')}</p>"
        named(tab, body, "alone")


def test_a_pill_taller_than_its_words_keeps_its_run(tab: Page) -> None:
    """A chip whose picture stands taller than its one line of words sits in its run as one.

    Its words sit on the baseline, low in the chip, so they miss the chip's middle.
    """
    tall = '<svg width="16" height="48"></svg>'
    chip = '<span style="display: inline-flex; align-items: baseline">{}{}</span>'.format(
        tall, '<span class="w">new</span>'
    )
    named(tab, f"<p>{row('One', 'two', 'three')} {chip} {row('alone')}</p>", "alone")


def test_a_box_drawn_on_two_lines_beside_the_last_word_keeps_it_company(tab: Page) -> None:
    """A column of two pieces set inline after a run's last word shares that word's line.

    The column draws lines of its own, yet sits in the line as one unit.
    """
    named(tab, f"<p>{row(*FIVE)}</p>", "alone")
    piece = '<span style="display: block">{}</span>'
    tops = "[...document.querySelectorAll('main a > span')].map((p) => p.offsetTop)"
    for display in ("inline-flex; flex-direction: column", "inline-block", "inline-table"):
        pieces = f'<a href="#" style="display: {display}">{piece.format("Two")}'
        pieces += piece.format("weaker") + "</a>"
        assert probed(tab, f"<p>{row(*FIVE)} {pieces}</p>") == [], display
        drawn_at = tab.evaluate(tops)
        assert drawn_at[0] < drawn_at[1], f"the {display} column's pieces didn't stack"
    # A word-by-word reveal waits with every word at 0, the column's own pieces too.
    fading = '<span class="w" style="opacity: 0">{}</span>'
    words = " ".join(fading.format(word) for word in FIVE)
    faded = '<span style="opacity: 0">{}</span>'
    column = f"{faded.format('Two')}{faded.format('weaker')}"
    pieces = f'<a href="#" style="display: inline-flex; flex-direction: column">{column}</a>'
    assert probed(tab, f"<p>{words} {pieces}</p>") == []


def test_a_judged_block_in_an_inline_block_keeps_its_fields_company(tab: Page) -> None:
    """A paragraph in an inline block in an item reads its own lines, its field beside."""
    field = '<input aria-label="Name" style="width: 120px">'
    inner = f'<p style="margin: 0">{row(*FIVE)} {field}</p>'
    unit = f'<span style="display: inline-block">{inner}</span>'
    assert probed(tab, f"<ul><li>Intro {unit}</li></ul>") == []


def test_a_box_fading_in_with_all_its_blocks_words_keeps_company(tab: Page) -> None:
    """A heading set inline-block, waiting at 0 with every word beside it, is judged as drawn.

    Hidden, it keeps no word company.
    """
    wait = '<span style="opacity: 0">{}</span>'
    heading = '<h3 style="display: inline-block; margin: 0">{}</h3>'
    faded = f"<ul><li>{wait.format(row(*FIVE))} {heading.format(wait.format('New'))}</li></ul>"
    assert probed(tab, faded) == []
    hidden = heading.format('<span style="visibility: hidden">New</span>')
    named(tab, f"<ul><li>{row(*FIVE)} {hidden}</li></ul>", "alone")


def test_lines_a_box_cuts_off_arent_read(tab: Page) -> None:
    """A blurb held to its first line, cut or clamped, ends where a reader stops seeing it.

    Its lines are 30 px apart, so the second starts well past a 30 px foot. The
    clamped words sit in a block of their own, since a clamped box's own
    children are set as blocks. Shown two lines, each is read to its word alone.
    """
    tall = "line-height: 30px; overflow: hidden"
    assert probed(tab, f'<p style="{tall}; max-height: 30px">{row(*FIVE)}</p>') == []
    named(tab, f'<p style="{tall}; max-height: 60px">{row(*FIVE)}</p>', "alone")
    clamp = "display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp"
    words = f"<span>{row(*FIVE)}</span>"
    assert probed(tab, f'<p style="{tall}; {clamp}: 1">{words}</p>') == []
    named(tab, f'<p style="{tall}; {clamp}: 2">{words}</p>', "alone")


def test_a_scrollers_lines_are_read_past_a_box_cutting_it_off(tab: Page) -> None:
    """A shell cut at one screen around a main that scrolls hides none of its lines."""
    shell = '<div style="height: 60px; overflow: hidden">{}</div>'
    scroller = '<div style="height: 60px; overflow-y: auto">{}</div>'
    below = f'<div style="height: 90px"></div><p>{row(*FIVE)}</p>'
    named(tab, shell.format(scroller.format(below)), "alone")


def test_a_box_that_scrolls_only_sideways_hides_what_a_card_around_it_cuts(tab: Page) -> None:
    """A wide table's wrapper scrolls sideways alone, so a card cut at one line hides the rest."""
    card = '<div style="line-height: 30px; max-height: 30px; overflow: hidden">{}</div>'
    wrapper = f'<div style="overflow-x: auto"><p style="margin: 0">{row(*FIVE)}</p></div>'
    assert probed(tab, card.format(wrapper)) == []


def test_a_break_kept_between_words_of_one_text_ends_the_run(tab: Page) -> None:
    """A signature on a line of its own after a kept break is no word alone."""
    signed = '<p style="white-space: pre-line">With thanks to all who helped\nJoel</p>'
    assert probed(tab, signed) == []


def test_words_no_reader_sees_arent_counted(tab: Page) -> None:
    """Words for the ear alone, or hidden, don't keep the last word company."""
    ear = '<span class="sr"> and the <b>whole</b> guide</span>'
    named(tab, f"<p>{row(*FIVE)}{ear}</p>", "alone")
    inline = '<span class="ear">and the whole guide</span>'
    named(tab, f"<p>{row(*FIVE)} {inline}</p>", "alone")
    hidden = '<span style="visibility: hidden">ghost</span>'
    named(tab, f"<p>{row(*FIVE)} {hidden}</p>", "alone")


def test_what_waits_at_no_opacity_inside_a_block_is_no_company(tab: Page) -> None:
    """A word or field shown only on hover draws nothing beside the last word."""
    ghost = '<span style="opacity: 0">ghost</span>'
    named(tab, f"<p>{row(*FIVE)} {ghost}</p>", "alone")
    field = '<input aria-label="Name" style="width: 120px; opacity: 0">'
    named(tab, f"<p>{row(*FIVE[:4])} {field} <kbd>↵</kbd></p>", "↵")
    # Nor does a chip whose words wait for a hover, as one line or as a column.
    chip = '<span style="display: {}"><span style="opacity: 0">copied</span>{}</span>'
    column = ("inline-flex; flex-direction: column", '<span style="opacity: 0">link</span>')
    for display, more in (("inline-block", ""), column):
        named(tab, f"<p>{row(*FIVE)} {chip.format(display, more)}</p>", "alone")


def test_a_quoted_word_keeps_none_of_the_pages_quote_marks_or_controls(tab: Page) -> None:
    """A page's words are quoted as data: a quote mark turns single, and a control goes.

    A double quote would end the quote early, and a bidi override would redraw the line.
    """
    word = 'a"\u202eb\u2066c\u2069'
    named(tab, f'<p>{row(*FIVE[:4])} <span class="w wide">{word}</span></p>', "a'bc")


def test_a_field_fading_in_with_its_whole_block_keeps_company(tab: Page) -> None:
    """Words waiting at 0 to fade in together are judged as drawn, and so is the field."""
    field = '<input aria-label="Name" style="width: 120px">'
    wrapped = f'<span style="opacity: 0">{row(*FIVE[:4])} {field} <kbd>↵</kbd></span>'
    assert probed(tab, f"<p>{wrapped}</p>") == []


def test_a_nav_isnt_judged_and_a_break_pre_keeps_ends_the_run(tab: Page) -> None:
    """A nav's words aren't the reader's to balance, and a kept break isn't a wrap.

    The newline is kept by the block, by an inline span, or in words passed over.
    """
    assert probed(tab, f"<nav><p>{row(*FIVE)}</p></nav>") == []
    last = row("alone")
    assert probed(tab, f'<p style="white-space: pre">{row(*FIVE[:4])}\n{last}</p>') == []
    kept = '<span style="white-space: pre">\n</span>'
    assert probed(tab, f"<p>{row(*FIVE[:4])}{kept}{last}</p>") == []
    unread = '<span aria-hidden="true">\n</span>'
    wraps = '<p style="white-space: pre-wrap">'
    assert probed(tab, f"{wraps}{row(*FIVE[:4])}{unread} {last}</p>") == []
    named(tab, f"<p>{row(*FIVE[:4])}{unread} {last}</p>", "alone")


def test_words_keeping_their_line_breaks_still_wrap_onto_one_word(tab: Page) -> None:
    """Pre-wrap, pre-line and break-spaces keep a line break and still wrap."""
    for style in ("pre-wrap", "pre-line", "break-spaces"):
        kept = f'<p style="white-space: {style}">'
        named(tab, f"{kept}{row(*FIVE)}</p>", "alone")
        assert probed(tab, f"{kept}{row(*FIVE[:4])}\n{row('alone')}</p>") == [], style
