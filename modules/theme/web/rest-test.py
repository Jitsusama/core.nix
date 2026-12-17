"""The web-design skill's at-rest probe (skill/rest.js), held to its cases in Chromium.

The probe came from Joel's words of 11 December 2026, "I reeally want all
interfaces to follow certain invariants", and from measuring his eight live
pages against what he had already said. Each case opens a small interface in
a desk's window (1440 by 900) or a phone's (390 by 844), every part's height
set in its style so no case leans on how a face draws, runs the probe on it
as a page's gate does, and reads what it answers. The cases pin each rule
from both sides: a legend standing free on the working surface or a fact, a
row's words, a drawer's, an empty place's and a foot's status; the same words drawn twice
within a window or in two of a kind, a window apart or for ears only; the
first row or map starting inside the first quarter of the window or past it;
the first row's ink on the title's edge or off it; the cursor's row painting
a fill or only its mark; a control boxed or set as words; and two drawn
words overlapping, touching or one drawn twice. The four in the middle came
from the look of the Code page he accepted that day, "i really like that new
look.", whose first row starts 210 px down a desk's window and 193 px down a
phone's. The
probe's path comes from WEB_SKILL, as the check running this sets it, and
its browser, its two windows and the page it opens from probe_browser.py,
loaded as a plugin.
"""

from typing import TYPE_CHECKING

import pytest
from probe_browser import PHONE, answered, text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("rest.js")
# Every part a block of a set height, so a case says where each thing ends.
STYLE = """
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font: 16px/20px serif; }
header, main, aside, section, figure, nav, p, h1, h2, ol, ul, li { display: block; }
header { height: 200px; }
li, [role="option"], [role="treeitem"] { height: 60px; }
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
# A control with nothing of the browser's own drawn on it, then one way each to box it.
BARE = """
.bare { appearance: none; border: 0; background: none; box-shadow: none; padding: 0; }
.ring { border: 1px solid; }
.lift { box-shadow: 0 1px 2px #0006; }
.line { border-bottom: 1px solid; }
.pill { background: #eee; border-radius: 1em; padding: 0 0.5em; }
kbd { border: 1px solid; border-radius: 0.4em; padding: 0 0.35em; }
"""
EXPLAINS = "explains at rest: "
TWICE = "said twice: "
HEAD_TALL = "head too tall: "
EDGES = "two left edges: "
BAND = "cursor is a band: "
BOX = "boxed control: "
OVER = "words over words: "


def probed(tab: Page, body: str, kind: str = INTERFACE, style: str = "") -> list[str]:
    """Open `body` as a page of `kind` and give what the probe answers."""
    return answered(tab, PROBE, STYLE + style, body, kind)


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


@pytest.mark.parametrize("unseen", ["opacity: 0", "visibility: hidden"])
def test_a_page_not_yet_shown_is_told_so(desk: Page, unseen: str) -> None:
    """A page held unseen until it draws would pass every rule, with nothing to measure."""
    found = probed(desk, worked(LEGEND + ROWS), style=f"body {{ {unseen}; }}")
    assert found == [
        (
            "a body that is shown, for what it holds at rest to be measured: run this once the "
            "page has drawn"
        )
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
    said, head = found
    assert said.startswith(f'{EXPLAINS}"Each tree is a repository'), found
    assert head.startswith(f"{HEAD_TALL}the first row to act on"), found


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


def test_a_foot_that_only_wraps_its_status_is_no_legend(desk: Page) -> None:
    """A redrawn page's foot is a paragraph round its one status, which may say why at length."""
    why = "Its daemon isn't answering: the daemon hung up."
    dot = '<span class="dot" aria-hidden="true"></span>'
    foot = f'<p class="foot">{dot}<span id="asof" role="status">{why}</span></p>'
    assert probed(desk, worked(beside=foot)) == []
    # Words of its own beside the status are a paragraph's again, whatever the status says.
    own = f'<p class="foot">{why} <span id="asof" role="status">Stale.</span></p>'
    found = probed(desk, worked(beside=own))
    assert [line[: len(EXPLAINS)] for line in found] == [EXPLAINS], found


def test_a_short_line_is_no_legend(desk: Page) -> None:
    """Seven words label; eight or more explain."""
    assert probed(desk, worked("<p>Whole is a purpose written, hollow none.</p>" + ROWS)) == []
    found = probed(desk, worked("<p>Whole is a purpose written, hollow is none.</p>" + ROWS))
    assert len(found) == 1, found


def test_a_legend_shown_on_approach_passes_at_rest(desk: Page) -> None:
    """What a mark means may show once its drawing has focus; the probe reads a page at rest."""
    style = "figure .legend { display: none; } figure:focus-within .legend { display: block; }"
    drawing = f'<figure tabindex="0"><svg viewBox="0 0 600 200"></svg>{LEGEND}</figure>'
    assert probed(desk, worked(ROWS + drawing), style=style) == []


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


def test_rows_of_one_outline_may_say_alike_things(desk: Page) -> None:
    """Two devices read in one minute each say when, though each row wears its own kind."""
    row = (
        '<div class="place {}" role="treeitem"><a href="#{}">{}</a> '
        "<span>read a moment ago</span></div>"
    )
    outline = row.format("thermostat heating", "a", "Hall") + row.format(
        "television on", "b", "Den"
    )
    assert probed(desk, worked(f'<div role="tree">{outline}</div>')) == []
    # Alike in tag alone, with no class or role in common, they are no two of a kind.
    apart = outline.replace(' role="treeitem"', "").replace("place ", "")
    assert probed(desk, worked(f"<div>{apart}</div>")) == [
        (
            f'{TWICE}"read a moment ago" is drawn twice within one window, in <span> and '
            "<span>: say it once, where it belongs"
        )
    ]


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


def test_a_first_row_past_the_first_quarter_is_named(phone: Page) -> None:
    """The Code page's first row began 675 px down a phone's 844, and the look he took 193."""
    found = probed(phone, worked(), style="header { height: 213px; }")
    assert found == [
        (
            f'{HEAD_TALL}the first row to act on, "KESTRL hovers over one field", starts 213 px '
            "down a first window of 844 px, past its first quarter: keep the head to a mark, a "
            "title and one sentence saying what the page is for, and start the work under them"
        )
    ]
    assert probed(phone, worked(), style="header { height: 211px; }") == []


def test_a_desks_first_quarter_is_its_own(desk: Page) -> None:
    """A quarter of a desk's 900 is 225 px: the Disk page's first row began 914 px down."""
    assert probed(desk, worked(), style="header { height: 225px; }") == []
    found = probed(desk, worked(), style="header { height: 914px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f"{HEAD_TALL}the first row to act on"), found
    assert "starts 914 px down a first window of 900 px" in found[0], found


def test_a_listbox_row_is_a_row_by_its_role(phone: Page) -> None:
    """A row the keys reach through its list holds no link of its own."""
    rows = '<div role="listbox" tabindex="0"><div role="option">KESTRL hovers</div></div>'
    found = probed(phone, worked(rows), style="header { height: 800px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f'{HEAD_TALL}the first row to act on, "KESTRL hovers"'), found


def test_a_row_laid_out_as_its_parts_is_measured_by_them(phone: Page) -> None:
    """A row set on its list's own grid has no box, and is where what it holds is."""
    rows = (
        '<div role="tree"><div role="treeitem" style="display: contents">'
        '<a href="#repo=core" style="display: block; height: 60px">core</a></div></div>'
    )
    assert probed(phone, worked(rows)) == []
    found = probed(phone, worked(rows), style="header { height: 400px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f'{HEAD_TALL}the first row to act on, "core", starts 400 px'), found


def test_rows_that_only_say_and_a_navs_are_not_the_first_thing(phone: Page) -> None:
    """A list of plain facts and the places aren't acted on; the first row that is, counts."""
    said = "<ul><li>Read from the node</li></ul>"
    places = '<nav><ul><li><a href="#all">Every cell</a></li></ul></nav>'
    found = probed(phone, worked(places + said + ROWS), style="header { height: 680px; }")
    assert len(found) == 1, found
    assert '"KESTRL hovers over one field"' in found[0], found


def test_a_walked_map_starts_in_the_first_quarter_too(desk: Page) -> None:
    """A walked map fills the window, and is held by where it starts, as a row is."""
    walked = '<div data-map tabindex="0" style="height: 700px"></div>'
    assert probed(desk, worked(walked)) == []
    found = probed(desk, worked(walked), style="header { height: 460px; }")
    assert len(found) == 1, found
    assert found[0].startswith(
        f"{HEAD_TALL}the first map to act on starts 460 px down a first window of 900 px, past "
        "its first quarter"
    ), found


def test_a_walked_map_keeps_its_own_edges(desk: Page) -> None:
    """A map runs the window's width, so what it draws is held to no title's edge."""
    walked = (
        '<div data-map tabindex="0" style="height: 600px"><a href="#cell=kestrl">KESTRL</a></div>'
    )
    assert probed(desk, worked(walked), style="header { margin-left: 60px; }") == []


def test_a_row_hung_left_of_the_title_or_set_in_from_it_is_named(desk: Page) -> None:
    """The third redraw hung each row's tree in a gutter: "different margins", he said."""
    gutter = "header, main { margin-left: 60px; } li { margin-left: -44px; }"
    found = probed(desk, worked(), style=gutter)
    assert found == [
        (
            f"{EDGES}the first row's ink starts 16 px in and the title's 60 px: set the mark, the "
            "title, its sentence and every row's drawing or name on one left edge, measured to "
            "the ink"
        )
    ]
    found = probed(desk, worked(), style="li { padding-left: 5px; }")
    assert len(found) == 1, found
    assert found[0].startswith(f"{EDGES}the first row's ink starts 5 px in and the title's 0"), (
        found
    )
    assert probed(desk, worked(), style="li { padding-left: 4px; }") == []


def test_a_rows_edge_is_its_drawings_ink_and_not_its_box(desk: Page) -> None:
    """A drawing's box holds room its lines don't reach; the eye lines up what is drawn."""
    tree = (
        '<svg viewBox="0 0 80 60" width="80" height="60" aria-hidden="true" '
        'style="margin-left: -{shift}px"><path d="M0 0h80" visibility="hidden"/>'
        '<path d="M10 50h60" stroke="currentColor"/></svg>'
    )
    rows = '<ul><li style="display: flex">{tree}<a href="#repo=core">core</a></li></ul>'
    held = rows.format(tree=tree.format(shift=10))
    assert probed(desk, worked(held)) == []
    boxed = rows.format(tree=tree.format(shift=0))
    found = probed(desk, worked(boxed))
    assert len(found) == 1, found
    assert found[0].startswith(f"{EDGES}the first row's ink starts 10 px in"), found


def test_words_for_ears_and_a_page_with_no_title_set_no_edge(desk: Page) -> None:
    """A label kept for a screen reader starts nowhere, and nor does a title that isn't there."""
    rows = (
        '<ul><li style="padding-left: 40px"><span class="sr" style="left: 0">Repository</span>'
        '<a href="#repo=core">core</a></li></ul>'
    )
    found = probed(desk, worked(rows))
    assert len(found) == 1, found
    assert found[0].startswith(f"{EDGES}the first row's ink starts 40 px in"), found
    untitled = f'<header></header><main id="main">{rows}</main>'
    assert probed(desk, untitled) == []
    wordless = (
        '<ul><li style="padding-left: 40px"><a href="#repo=core"><span class="sr">core</span></a>'
        "</li></ul>"
    )
    assert probed(desk, worked(wordless)) == [], "a row with no ink has no edge"


CURSOR = '<ul role="listbox"><li role="option" aria-selected="true"{more}>KESTRL hovers</li></ul>'


@pytest.mark.parametrize(
    ("paint", "how"),
    [
        ("[aria-selected] { background: rgb(0 0 0 / 6%); }", "a fill"),
        ("[aria-selected] { background-image: linear-gradient(90deg, #eee, #fff); }", "a fill"),
        (
            (
                "[aria-selected] { position: relative; } [aria-selected]::before { content: ''; "
                "position: absolute; inset: 0; background: #eee; }"
            ),
            "a fill",
        ),
        ("[aria-selected] { border: 1px solid; }", "an edge round itself"),
        ("[aria-selected] { border-block: 1px solid; }", "an edge round itself"),
        ("[aria-selected] { box-shadow: inset 0 0 0 1px; }", "a shadow"),
    ],
    ids=["tint", "gradient", "laid under", "frame", "two rules", "ring"],
)
def test_a_cursor_drawn_as_a_band_or_a_frame_is_named(desk: Page, paint: str, how: str) -> None:
    """Code, Forage and Murmurs each filled the cursor's row; he likes "the ink and sprig"."""
    found = probed(desk, worked(CURSOR.format(more="")), style=paint)
    assert found == [
        (
            f'{BAND}"KESTRL hovers" holds the cursor and paints {how}: say where the cursor is by '
            "the ink of its name and a mark in its margin, and let the rest recede"
        )
    ]


@pytest.mark.parametrize(
    "paint",
    [
        "[aria-selected] { color: green; }",
        "[aria-selected] { background: rgb(0 0 0 / 0%); }",
        "[aria-selected] { background: transparent; border-left: 2px solid; }",
        "[aria-selected] { border: 1px solid transparent; }",
        (
            "[aria-selected] { position: relative; } [aria-selected]::before { content: ''; "
            "position: absolute; left: -24px; width: 16px; height: 10px; background: green; }"
        ),
        (
            "[aria-selected] { position: relative; } [aria-selected]::before { content: ''; "
            "position: absolute; inset: 0; background: green; "
            "mask-image: linear-gradient(#000, #000); mask-size: 16px 10px; "
            "mask-repeat: no-repeat; }"
        ),
    ],
    ids=["ink", "clear", "one line", "clear frame", "a small mark", "a masked mark"],
)
def test_a_cursor_said_by_its_ink_and_a_mark_passes(desk: Page, paint: str) -> None:
    """The home's cursor is the tint on its name and a sprig cut by a mask in the margin."""
    assert probed(desk, worked(CURSOR.format(more="")), style=paint) == []


def test_a_band_is_the_cursors_and_not_a_navs_or_a_hidden_rows(desk: Page) -> None:
    """The place a nav marks as this page isn't the cursor, and a row not drawn paints nothing."""
    style = "[aria-current], [aria-selected] { background: #eee; }"
    places = '<nav><a href="/" aria-current="page">Your Sites</a></nav>'
    assert probed(desk, worked(places + ROWS), style=style) == [], "a nav's place"
    assert probed(desk, worked(ROWS + CURSOR.format(more=" hidden")), style=style) == [], "hidden"
    off = CURSOR.replace('"true"', '"false"').format(more="")
    assert probed(desk, worked(off), style=style) == [], "not the cursor"
    current = ROWS.replace("<li>", '<li aria-current="true">', 1)
    found = probed(desk, worked(current), style=style)
    assert len(found) == 1, found
    assert found[0].startswith(f'{BAND}"KESTRL hovers over one field" holds the cursor'), found


@pytest.mark.parametrize(
    ("control", "how"),
    [
        ('<button type="button">Open them</button>', "a fill"),
        ('<button type="button" class="bare ring">Copy</button>', "an edge round itself"),
        ('<button type="button" class="bare lift">Copy</button>', "a shadow"),
        ('<input type="search" aria-label="Find a repository">', "a fill"),
        ('<select aria-label="Order"><option>Newest</option></select>', "a fill"),
        ('<a href="mycelium:repository/core" class="pill">Open in the Launcher</a>', "a fill"),
        ('<span role="button" tabindex="0" class="pill">Zoom in</span>', "a fill"),
        ('<details><summary class="pill">Resting</summary></details>', "a fill"),
    ],
    ids=["button", "ringed", "lifted", "field", "select", "link", "by role", "summary"],
)
def test_a_control_boxed_at_rest_is_named(desk: Page, control: str, how: str) -> None:
    """He despised "the buttons on all of the pages": Code, Network and System each boxed one."""
    found = probed(desk, worked(ROWS + control), style=BARE)
    assert len(found) == 1, found
    assert found[0].startswith(f"{BOX}the <"), found
    assert found[0].endswith(
        f"paints {how} at rest: set it as words, its key drawn beside them where it has one, "
        "or as a field with one line under it"
    ), found


def test_a_boxed_control_is_named_by_its_words_or_its_label(desk: Page) -> None:
    """A line says which control, by what it shows or what it is called."""
    found = probed(desk, worked(ROWS + '<button type="button">Open them</button>'))
    assert found[0].startswith(f'{BOX}the <button> "Open them" paints a fill'), found
    field = '<input type="search" aria-label="Find a repository">'
    found = probed(desk, worked(ROWS + field))
    assert found[0].startswith(f'{BOX}the <input> "Find a repository" paints a fill'), found


@pytest.mark.parametrize(
    "control",
    [
        '<button type="button" class="bare">Keys <kbd>?</kbd></button>',
        '<a href="/">Your Sites</a>',
        '<input type="search" class="bare line" aria-label="Find a repository">',
        '<button type="button" hidden>Open them</button>',
        '<button type="button" style="visibility: hidden">Open them</button>',
        '<a href="#main" class="pill" style="position: absolute; top: -80px">Skip to the page</a>',
        '<dialog><button type="button">Close</button></dialog>',
        '<label><input type="checkbox"> Resting too</label>',
    ],
    ids=[
        "words and a key",
        "link",
        "one line",
        "hidden",
        "unseen",
        "parked",
        "in a list shut",
        "tick",
    ],
)
def test_a_control_set_as_words_passes(desk: Page, control: str) -> None:
    """The look he took sets each way out as words, its key drawn beside them."""
    assert probed(desk, worked(ROWS + control), style=BARE) == []


def test_a_cursor_that_is_a_link_is_the_bands_and_not_a_box(desk: Page) -> None:
    """One thing wrong is said once: a filled row that is its own link is a band."""
    link = '<a href="#cell=kestrl" aria-current="true" style="background: #eee">KESTRL hovers</a>'
    found = probed(desk, worked(f"<ul><li>{link}</li></ul>"))
    assert len(found) == 1, found
    assert found[0].startswith(BAND), found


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
    assert probed(desk, worked(ROWS + apart)) == []
    assert probed(desk, worked(ROWS + halo)) == []


def test_a_drawn_word_not_shown_overlaps_nothing(desk: Page) -> None:
    """A variant drawn for another width, and kept unseen, isn't on the page."""
    unseen = '<text x="100" y="40" visibility="hidden">up</text>'
    texts = f'<text x="10" y="40">1122 days ago</text>{unseen}'
    style = 'style="font: 16px monospace"'
    hidden = f'<figure><svg viewBox="0 0 600 200" {style}>{texts}</svg></figure>'
    assert probed(desk, worked(ROWS + hidden)) == []
