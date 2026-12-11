"""The web-design skill's at-rest probe (skill/rest.js), held to its cases in Chromium.

The probe came from Joel's words of 11 December 2026, "I reeally want all
interfaces to follow certain invariants", and from measuring his eight live
pages against what he had already said. Each case opens a small interface in
a desk's window (1440 by 900) or a phone's (390 by 844), every part's height
set in its style so no case leans on how a face draws, runs the probe on it
as a page's gate does, and reads what it answers. The cases pin each rule
from both sides: a legend standing free on the working surface or a fact, a
row's words, a drawer's and an empty place's; the same words drawn twice
within a window or in two of a kind, a window apart or for ears only; the
first row whole in the first window or cut by it, and a map above its middle
or below; and two drawn words overlapping, touching or one drawn twice. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from playwright.sync_api import Page, ViewportSize

PROBE = (Path(os.environ["WEB_SKILL"]) / "rest.js").read_text()
ORIGIN = "http://rest.test/"
DESK: ViewportSize = {"width": 1440, "height": 900}
PHONE: ViewportSize = {"width": 390, "height": 844}
# Every part a block of a set height, so a case says where each thing ends.
STYLE = """
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font: 16px/20px serif; }
header, main, aside, section, figure, nav, p, h1, h2, ol, ul, li { display: block; }
header { height: 300px; }
li, [role="option"] { height: 60px; }
[hidden] { display: none; }
figure svg { display: block; width: 600px; height: 200px; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden;
      clip-path: inset(50%); white-space: nowrap; }
"""
INTERFACE = ' data-kind="interface"'
HEAD = '<header><h1>Your Cells, <em>Now</em></h1><p class="lede">Two cells, one stuck.</p></header>'
ROWS = (
    '<ul><li><a href="#cell=kestrl">KESTRL</a> hovers over one field</li>'
    '<li><a href="#cell=osprey">OSPREY</a> fishes the far shore</li></ul>'
)
LEGEND = (
    '<p class="legend">Whole is a purpose written, hollow is none yet, and a dotted arc joins '
    "a cell to one serving it.</p>"
)
EXPLAINS = "explains at rest: "
TWICE = "said twice: "
FIRST = "first thing cut: "
OVER = "words over words: "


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


def probed(tab: Page, body: str, kind: str = INTERFACE, style: str = "") -> list[str]:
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


def worked(inside: str = ROWS, beside: str = "") -> str:
    """Give an interface: its head, then `inside` its main and `beside` after it."""
    return f'{HEAD}<main id="main">{inside}</main>{beside}'


def test_an_interface_of_rows_under_its_head_passes_at_a_desk_and_on_a_phone(desk: Page) -> None:
    """A head, then rows that each link to their thing, and nothing else."""
    assert probed(desk, worked()) == []
    desk.set_viewport_size(PHONE)
    assert probed(desk, worked()) == []


def test_a_page_to_read_is_another_probes(desk: Page) -> None:
    """A page to read explains itself in paragraphs, which first.js and help.js hold."""
    assert probed(desk, worked(LEGEND + ROWS), kind="") == []


def test_an_interface_with_no_main_is_told_so(desk: Page) -> None:
    """Nothing to measure is said, never passed."""
    found = probed(desk, f"{HEAD}{ROWS}")
    assert found == [
        "a <main> holding the interface's work, for what it shows at rest to be measured"
    ]


def test_a_legend_beside_the_rows_is_named(desk: Page) -> None:
    """Five live pages stood one under a drawing or a list on 11 December 2026."""
    found = probed(desk, worked(LEGEND + ROWS))
    assert found == [
        (
            f'{EXPLAINS}"Whole is a purpose written, hollow is none yet, " stands on the working '
            "surface with no figure and no link in it, so it is a legend or help: show what a "
            "mark means on the mark, at hover, focus and tap, and in the Keys list"
        )
    ]


def test_a_caption_under_a_drawing_outside_main_is_named_too(desk: Page) -> None:
    """The Code page's grove stood in its head's own section, its legend under it."""
    grove = (
        '<section><figure><svg viewBox="0 0 600 200" role="img" aria-label="The grove"></svg>'
        "<figcaption>Each tree is a repository, and its crown grows with the trees cut "
        "from it.</figcaption></figure></section>"
    )
    found = probed(desk, f"{HEAD}{grove}<main id='main'>{ROWS}</main>")
    assert len(found) == 1, found
    assert found[0].startswith(f'{EXPLAINS}"Each tree is a repository'), found


@pytest.mark.parametrize(
    "fact",
    [
        "<p>Processor busy nine parts in ten, with 20 of 64 GB of memory free and charging.</p>",
        (
            '<p>Joined through the mycelium to <a href="#repo=notes">notes</a>, by the cells '
            "at work across both of them.</p>"
        ),
        (
            "<p>Written to the drive on <time>8 Dec</time>, the most in the nine days kept "
            "before the newest.</p>"
        ),
    ],
    ids=["a figure", "a link", "a time"],
)
def test_a_sentence_of_fact_is_no_legend(desk: Page, fact: str) -> None:
    """A figure, a link to a thing or a time makes a paragraph a fact about the work."""
    assert probed(desk, worked(fact + ROWS)) == []


@pytest.mark.parametrize(
    "placed",
    [
        "<ul><li><p>{words}</p><a href='#cell=kestrl'>KESTRL</a></li></ul>",
        "<aside><p>{words}</p></aside>" + ROWS,
        "<p class='empty'>{words}</p>",
        "<p role='status'>{words}</p>" + ROWS,
        "<footer><p>{words}</p></footer>" + ROWS,
        "<p hidden>{words}</p>" + ROWS,
        "<p style='visibility: hidden'>{words}</p>" + ROWS,
        "<div class='sr'><p style='width: 600px'>{words}</p></div>" + ROWS,
    ],
    ids=["row", "drawer", "empty place", "status", "close", "hidden", "unseen", "ears"],
)
def test_words_off_the_working_surface_are_no_legend(desk: Page, placed: str) -> None:
    """A row's own words, a drawer's, an empty place's and the close aren't beside the work."""
    words = "Whole is a purpose written, hollow is none yet, and nothing here counts."
    assert probed(desk, worked(placed.format(words=words))) == []


def test_a_short_line_is_no_legend(desk: Page) -> None:
    """Seven words label; eight or more explain."""
    assert probed(desk, worked("<p>Whole is a purpose written, hollow none.</p>" + ROWS)) == []
    found = probed(desk, worked("<p>Whole is a purpose written, hollow is none.</p>" + ROWS))
    assert len(found) == 1, found


def test_a_legend_shown_on_approach_passes_at_rest(desk: Page) -> None:
    """What a mark means may show once its drawing has focus; the probe reads a page at rest."""
    style = "figure .legend { display: none; } figure:focus-within .legend { display: block; }"
    drawing = f'<figure tabindex="0"><svg viewBox="0 0 600 200"></svg>{LEGEND}</figure>'
    assert probed(desk, worked(drawing + ROWS), style=style) == []


def test_a_rows_words_drawn_again_in_its_drawer_are_named(desk: Page) -> None:
    """Forage drew the cursor's purpose in its row and again in the panel beside it."""
    rows = (
        '<section><ul><li><a href="#cell=kestrl">KESTRL</a> '
        "<span>KESTRL learns to hover over one field.</span></li></ul></section>"
    )
    drawer = "<aside><h2>KESTRL</h2><p>KESTRL learns to hover over one field.</p></aside>"
    found = probed(desk, worked(rows, beside=drawer))
    assert found == [
        (
            f'{TWICE}"KESTRL learns to hover over one field." is drawn twice within one window, '
            "in <span> and <p>: say it once, where it belongs"
        )
    ]


def test_two_of_a_kind_may_say_alike_things(desk: Page) -> None:
    """Two rows of one list, and two machines' parts, say the same words of different things."""
    rows = (
        '<ul><li><a href="#a">KESTRL</a> <span>Waits on you for one thing</span></li>'
        '<li class="cursor"><a href="#b">OSPREY</a> <span>Waits on you for one thing</span></li>'
        "</ul>"
    )
    parts = (
        '<section class="machine watch"><a href="#map">See them on the map</a></section>'
        '<section class="machine"><a href="#map">See them on the map</a></section>'
    )
    assert probed(desk, worked(rows + parts)) == []


def test_two_words_are_a_name_and_no_saying(desk: Page) -> None:
    """A drawer's heading names what is open, as its row does."""
    rows = '<section><ul><li><a href="#cell=kestrl">Kitchen Printer</a></li></ul></section>'
    assert probed(desk, worked(rows, beside="<aside><h2>Kitchen Printer</h2></aside>")) == []


def test_the_same_words_a_window_apart_are_no_repeat(desk: Page) -> None:
    """A window says each thing once; a long page may say it again a screen later."""
    said = "<p>The disk holds 659 GiB of what it can.</p>"
    near = f'<section>{said}</section><aside style="margin-top: 700px">{said}</aside>'
    far = f'<section>{said}</section><aside style="margin-top: 900px">{said}</aside>'
    assert len(probed(desk, worked(ROWS + near))) == 1
    assert probed(desk, worked(ROWS + far)) == []


def test_words_for_ears_only_repeat_nothing(desk: Page) -> None:
    """A label a screen reader hears beside the words a reader sees takes no room."""
    rows = (
        '<section><ul><li><a href="#a">KESTRL</a> <span>Find a cell by name</span></li></ul>'
        '</section><aside><span class="sr"><b>Find a cell by name</b></span></aside>'
    )
    assert probed(desk, worked(rows)) == []


def test_a_first_row_cut_by_the_window_is_named(phone: Page) -> None:
    """Forage's first row began at 93% of a phone's window and Murmurs' at 92%."""
    found = probed(phone, worked(), style="header { height: 800px; }")
    assert found == [
        (
            f'{FIRST}the first row to act on, "KESTRL hovers over one field", ends 16 px under a '
            "first window of 844 px: shorten what stands above it by what it leaves out, so the "
            "work shows whole on arrival"
        )
    ]
    assert probed(phone, worked(), style="header { height: 784px; }") == []


def test_a_first_row_under_the_window_is_named(desk: Page) -> None:
    """The Disk page's first row began under the window at both sizes."""
    found = probed(desk, worked(), style="header { height: 914px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f"{FIRST}the first row to act on"), found
    assert "ends 74 px under a first window of 900 px" in found[0], found


def test_a_listbox_row_is_a_row_by_its_role(phone: Page) -> None:
    """A row the keys reach through its list holds no link of its own."""
    rows = '<div role="listbox" tabindex="0"><div role="option">KESTRL hovers</div></div>'
    found = probed(phone, worked(rows), style="header { height: 800px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f'{FIRST}the first row to act on, "KESTRL hovers"'), found


def test_rows_that_only_say_and_a_navs_are_not_the_first_thing(phone: Page) -> None:
    """A list of plain facts and the places aren't acted on; the first row that is, counts."""
    said = "<ul><li>Read from the node</li></ul>"
    places = '<nav><ul><li><a href="#all">Every cell</a></li></ul></nav>'
    found = probed(phone, worked(places + said + ROWS), style="header { height: 680px; }")
    assert len(found) == 1, found
    assert '"KESTRL hovers over one field"' in found[0], found


def test_a_map_taller_than_what_is_left_starts_above_the_middle(desk: Page) -> None:
    """A walked map fills the window, so it is held by where it starts."""
    walked = '<div data-map tabindex="0" style="height: 700px"></div>'
    assert probed(desk, worked(walked)) == []
    found = probed(desk, worked(walked), style="header { height: 460px; }")
    assert found == [
        (
            f"{FIRST}the first map to act on starts 460 px down a first window of 900 px, past "
            "its middle: shorten what stands above it"
        )
    ]


def test_an_interface_with_nothing_to_act_on_yet_passes(desk: Page) -> None:
    """An empty place says what will fill it, and has no first row to cut."""
    assert probed(desk, worked('<p class="empty">Murmurs land here as sessions talk.</p>')) == []


def drawing(*words: tuple[str, str, str]) -> str:
    """Give a drawing setting each of `words`, an x, a y and its text, in 16 px type."""
    texts = "".join(f'<text x="{x}" y="{y}">{said}</text>' for x, y, said in words)
    return (
        '<figure><svg viewBox="0 0 600 200" role="group" aria-label="The network" '
        f'style="font: 16px monospace">{texts}</svg></figure>'
    )


def test_a_drawn_word_standing_on_another_is_named(desk: Page) -> None:
    """The Network page's speed-test age ran into its modem's label on 11 December 2026."""
    found = probed(desk, worked(drawing(("10", "40", "1122 days ago"), ("100", "40", "up"))))
    assert len(found) == 1, found
    assert found[0].startswith(f'{OVER}the drawn words "1122 days ago" and "up" overlap by'), found


def test_drawn_words_apart_and_a_word_drawn_twice_pass(desk: Page) -> None:
    """Words on lines of their own don't meet, and a halo is its word drawn under itself."""
    apart = drawing(("10", "40", "1122 days ago"), ("10", "80", "up"))
    halo = drawing(("10", "40", "Modem"), ("10", "40", "Modem"))
    assert probed(desk, worked(apart + ROWS)) == []
    assert probed(desk, worked(halo + ROWS)) == []


def test_a_drawn_word_not_shown_overlaps_nothing(desk: Page) -> None:
    """A variant drawn for another width, and kept unseen, isn't on the page."""
    unseen = '<text x="100" y="40" visibility="hidden">up</text>'
    texts = f'<text x="10" y="40">1122 days ago</text>{unseen}'
    style = 'style="font: 16px monospace"'
    hidden = f'<figure><svg viewBox="0 0 600 200" {style}>{texts}</svg></figure>'
    assert probed(desk, worked(hidden + ROWS)) == []
