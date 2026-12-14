"""The machines' page's list of keys is the kit's card, read in a browser at rest.

The kit draws the list of keys once for every page (keylist.css, keylist.ts) and shows it
(keys.ts), so one page's list measured is every page's. This is the machines' page as Nix
builds it, served by the real local-sites server beside a stand-in system daemon holding
system.json, as reads-live-test.py serves it, with "?" pressed. What this and
keys-in-use-live-test.py, which presses, holds and walks the list, both read it by is
modules/local-sites/tests/keys_sheet.py.

The list must be a card low in the window and centred, an em and a half of its own type
above the window's foot, on the theme's deepest ground at nine tenths over the page blurred,
one hairline round it and the theme's corners, with the page behind it neither dimmed nor
made to wait; take a small share of the window's height at each size it is read in, the
whole of it in sight; move nothing behind it as it comes, in a browser whose scrollbars take
room; leave focus where it was and ring nothing, however it is shown; say each key and its
meaning on one line in the reader's own size of type, the keys in the strongest ink and the
keys' own face with no cap, a group's keys in one column; stand its groups side by side
while every meaning keeps one line and under one another once they wouldn't, then sharing
one column of keys in a card as wide as its widest row; stand three groups in two columns
where only two fit, the two that share a column as close beside a longer group as beside
a shorter; end with the look as three words,
the worn one in the strongest ink over a rule in the page's tint, none of them boxed; under
a finger give each look a whole target that reaches no neighbour's word; scroll its rows
inside it in a window too short for them, the look still in sight and the page staying where
it was; read on its ground, each ink, by both measures of contrast; give its ground whole
to a reader who asks for less to show through, and keep its edge under forced colours; come
and go without moving for a reader who asks for less motion; show at the head's Keys with no
script, its keys and no look; and tell a reader of the screen its name, that a key showed
it, and on the head's Keys whether it is shown.
"""

import itertools
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest
from keys_sheet import (
    BEHIND,
    HAIR,
    HIS_SIZES,
    MEASURED,
    SHORT,
    WITHIN,
    beside_its_daemon,
    drawing_its_scrollbars,
    fingered,
    heard,
    is_open,
    lightness_contrast,
    near,
    opened_at,
    over,
    ratio,
    same_ink,
    stands_live,
)
from live_page import LOOKS, SIZES
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

HERE = Path(__file__).parent
# The reader's own size of type, which the card is set in on every page, in px.
MEDIUM = 16
# The most of a window's height the card may take: at a desk's sizes, and on a phone, where
# its groups stand under one another.
SHARE, SHARE_STACKED = 0.3, 0.45
# A colour's strength where nothing shows through it, and the ground's: nine tenths of that.
WHOLE = 255
CLOUDY = 0.9 * WHOLE
# How long a scroll the card handed on would take to move the page: it is watched this long
# for nothing to happen.
HANDED_ON_MS = 500
# The least each ink must read at on the card's ground: WCAG's ratio for words, and APCA's
# sizes for words to read and for a label.
RATIO, READ, LABEL = 4.5, 75, 60
# The page's outline, which holds focus while its rows are walked, and the head's way to the
# list of keys.
OUTLINE, KEYS = "#outline", ".page-head .way-keys"
# The ways the list is shown: the key, which the kit's script answers, and the head's Keys at
# a press and at Return, which the browser answers itself.
WAYS_IN = ["?", "a press on Keys", "Return on Keys"]
# What is said to a reader of the screen as a key shows the list.
SAID = "Keys listed. Tab reaches the look."
# Two frames on, by when a line that speaks has been given its words.
SETTLED = "() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))"
# The looks' words, in the order the card says them.
WORDS = ["Light", "System", "Dark"]


@pytest.fixture
def served(tmp_path: Path) -> Iterator[str]:
    """Serve the page beside a stand-in system daemon holding system.json, giving its address."""
    yield from beside_its_daemon(tmp_path, "system", HERE / "system.json")


def shows_by(page: Page, way: str) -> dict[str, Any]:
    """Show the list of keys by `way`, one of WAYS_IN, saying where focus was just before.

    A press on Keys puts focus on Keys, as a press on any button does, so that is where focus
    was for it.
    """
    page.locator(OUTLINE if way == "?" else KEYS).focus()
    before: dict[str, Any] = page.evaluate(MEASURED)["focus"]
    if way == "?":
        page.keyboard.press("?")
    elif way == "a press on Keys":
        page.locator(KEYS).click()
    else:
        page.keyboard.press("Enter")
    is_open(page, f"{way} didn't show the list of keys")
    return before


def less_shows_through(page: Page) -> None:
    """Have `page` answer as it does for a reader who asks for less transparency."""
    asked = {"name": "prefers-reduced-transparency", "value": "reduce"}
    page.context.new_cdp_session(page).send("Emulation.setEmulatedMedia", {"features": [asked]})
    if not page.evaluate("() => matchMedia('(prefers-reduced-transparency: reduce)').matches"):
        pytest.fail("the browser never asked for less transparency")


@pytest.mark.parametrize("look", LOOKS)
def test_the_list_is_a_card_low_in_the_window_cloudy_over_the_page_undimmed(
    browser: Browser, served: str, look: str
) -> None:
    with opened_at(browser, served, SIZES[-1], look) as page:
        said = page.evaluate(MEASURED)
        card, (wide, tall) = said["card"], said["window"]
        assert near(tall - card["bottom"], said["inset"]), (
            f"the card ends {tall - card['bottom']} px above the foot, not {said['inset']}"
        )
        # The page keeps room for a scrollbar whether one is drawn or not, so its middle,
        # and not the window's, is where the card's is.
        middle = (said["page"]["left"] + said["page"]["right"]) / 2
        assert near((card["left"] + card["right"]) / 2, middle), (
            f"the card's middle is at {(card['left'] + card['right']) / 2} px, the page's {middle}"
        )
        assert card["right"] <= wide, f"the card runs out of a window {wide} px wide"
        assert max(said["edge"]) <= 1, f"the card's border is wider than a hairline: {said['edge']}"
        assert min(said["edge"]) > 0, f"the card has a side with no hairline: {said['edge']}"
        assert same_ink(said["edgeInk"], said["rule"]), (
            f"the card's hairline is {said['edgeInk']}, not the theme's edge {said['rule']}"
        )
        assert near(said["corner"], said["radius"], 0), (
            f"the card's corners turn by {said['corner']} px, not the theme's {said['radius']}"
        )
        *ground, strength = said["ground"]
        assert same_ink(ground, said["deepest"][:3]), (
            f"the card stands on {ground}, not the theme's deepest ground {said['deepest']}"
        )
        assert near(strength, CLOUDY, 1.5), f"the card's ground is {strength} of 255 strong"
        assert "blur(12px)" in said["blur"], f"the page isn't blurred under it: {said['blur']}"
        assert said["shadow"] != "none", "the card casts no shadow, so it doesn't float"
        assert said["backdrop"][3] == 0, f"the page behind is dimmed: {said['backdrop']}"
        assert not said["modal"], "the page behind is made to wait: the list is modal"


@pytest.mark.parametrize("size", HIS_SIZES)
def test_the_card_takes_a_small_share_of_the_window_and_is_whole_in_it(
    browser: Browser, served: str, size: tuple[int, int]
) -> None:
    with opened_at(browser, served, size) as page:
        said = page.evaluate(MEASURED)
        card, (wide, tall) = said["card"], said["window"]
        most = SHARE_STACKED if said["stacked"] else SHARE
        assert card["height"] <= most * tall, (
            f"the card takes {card['height'] / tall:.0%} of a window {tall} px tall, not {most:.0%}"
        )
        assert card["left"] >= said["items"] - WITHIN, f"the card starts at {card['left']} px"
        assert card["right"] <= wide - said["items"] + WITHIN, (
            f"the card ends at {card['right']} px of {wide}, inside its margin"
        )
        assert card["top"] >= said["inset"] - WITHIN, f"the card starts {card['top']} px down"
        rows, room, _ = said["rowsRoom"]
        assert room <= rows, f"the rows scroll in a window tall enough: {room} px in {rows}"
        assert said["pageWide"] <= wide, f"the page scrolls sideways: {said['pageWide']} of {wide}"
        wrapped = [row["says"] for row in said["rows"] if row["lines"] != 1]
        assert not wrapped, f"at {size} these keys' meanings take more than a line: {wrapped}"


def test_nothing_behind_the_card_moves_as_it_comes(served: str) -> None:
    """A page laid out again as its list comes twitches, which a scrollbar taking room shows."""
    with (
        drawing_its_scrollbars() as browser,
        opened_at(browser, served, (700, 400), first=stands_live) as page,
    ):
        wide, inner = page.evaluate("() => [document.documentElement.clientWidth, innerWidth]")
        assert wide < inner, "no scrollbar takes room, so a page laid out again wouldn't show"
        moved: list[str] = []
        # A live page draws its readings as they come, so a box that moved is looked at once
        # more before it is held against the list.
        for _ in range(2):
            before = page.evaluate(BEHIND)
            page.keyboard.press("?")
            is_open(page, "? didn't show the list of keys")
            after = page.evaluate(BEHIND)
            moved = [was for was, now in zip(before, after, strict=True) if was != now]
            if not moved:
                break
            page.keyboard.press("?")
            is_open(page, "? left the list of keys up", still=False)
        assert not moved, f"{len(moved)} of {len(before)} boxes moved as the list came: {moved[:3]}"


def test_nothing_behind_the_card_moves_as_a_look_is_first_worn(served: str) -> None:
    """Wearing a look restyles the root, and a root first restyled read the window's width anew.

    Only the first wear of a visit could move the page, so it is taken once and never again.
    """
    with (
        drawing_its_scrollbars() as browser,
        opened_at(browser, served, (700, 400), first=stands_live) as page,
    ):
        wide, inner = page.evaluate("() => [document.documentElement.clientWidth, innerWidth]")
        assert wide < inner, "no scrollbar takes room, so a page laid out again wouldn't show"
        page.keyboard.press("?")
        is_open(page, "? didn't show the list of keys")
        page.keyboard.press("Tab")
        before = page.evaluate(BEHIND)
        page.keyboard.press("ArrowRight")
        expect(page.locator("html"), "an arrow on the look wore none").to_have_attribute(
            "data-theme", "dark"
        )
        after = page.evaluate(BEHIND)
        moved = [was for was, now in zip(before, after, strict=True) if was != now]
        assert not moved, (
            f"{len(moved)} of {len(before)} boxes moved as a look was worn: {moved[:3]}"
        )


@pytest.mark.parametrize("way", WAYS_IN)
def test_the_list_leaves_focus_where_it_was_and_rings_nothing(
    browser: Browser, served: str, way: str
) -> None:
    with opened_at(browser, served, SIZES[-1], first=stands_live) as page:
        before = shows_by(page, way)
        shown = page.evaluate(MEASURED)["focus"]
        assert not shown["inList"], f"the list took focus as it came: {shown['holder']}"
        assert shown["holder"] == before["holder"], (
            f"focus moved from {before['holder']} to {shown['holder']} as the list came"
        )
        ringed = [each for each in shown["ringed"] if each not in before["ringed"]]
        assert not ringed, f"shown by {way} the list ringed {ringed}, which nobody chose"
        page.keyboard.press("Escape")
        is_open(page, "Escape left the list of keys up", still=False)
        after = page.evaluate(MEASURED)["focus"]
        assert after["holder"] == before["holder"], (
            f"focus went to {after['holder']} as the list went, from {before['holder']}"
        )


def test_each_key_and_its_meaning_take_one_line_in_the_readers_own_size(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        assert said["em"] == MEDIUM, f"the card is set in {said['em']} px, not the reader's own"
        meaning, key = said["meaning"], said["key"]
        assert meaning["px"] == MEDIUM, f"a meaning is set in {meaning['px']} px"
        assert meaning["face"] == said["faces"]["serif"], f"a meaning is in {meaning['face']}"
        assert same_ink(meaning["ink"], said["text"]), f"a meaning's ink is {meaning['ink']}"
        assert key["face"] == said["faces"]["mono"], f"a key is in {key['face']}"
        assert same_ink(key["ink"], said["strong"]), (
            f"a key's ink is {key['ink']}, not the strongest"
        )
        for row in said["rows"]:
            name, words = row["key"], row["meaning"]
            assert row["lines"] == 1, f"the meaning of {row['says']} takes {row['lines']} lines"
            assert name["top"] < words["bottom"], f"{row['says']} stands over its meaning"
            assert name["bottom"] > words["top"], f"{row['says']} stands under its meaning"
            assert name["right"] < words["left"], f"{row['says']} runs into its meaning"
        for group in range(len(said["groups"])):
            mine = [row for row in said["rows"] if row["group"] == group]
            keys = {round(row["key"]["left"]) for row in mine}
            meanings = {round(row["meaning"]["left"]) for row in mine}
            assert len(keys) == 1, f"group {group}'s keys start at {sorted(keys)}, not one column"
            assert len(meanings) == 1, f"group {group}'s meanings start at {sorted(meanings)}"


def test_the_groups_stand_side_by_side_while_every_meaning_keeps_one_line(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        first, second = said["groups"]
        assert not said["stacked"], "the groups are stacked in a window wide enough for both"
        assert near(first["top"], second["top"]), "the groups don't start on one line"
        assert near(second["left"] - first["right"], said["frames"]), (
            f"the groups stand {second['left'] - first['right']} px apart, not {said['frames']}"
        )


def test_the_groups_stand_under_one_another_once_they_would_not_fit(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[0]) as page:
        said = page.evaluate(MEASURED)
        assert said["stacked"], "the groups aren't stacked at a phone's width"
        keys = {round(row["key"]["left"]) for row in said["rows"]}
        meanings = {round(row["meaning"]["left"]) for row in said["rows"]}
        assert len(keys) == 1, f"the groups' keys start at {sorted(keys)}, not one column"
        assert len(meanings) == 1, f"the groups' meanings start at {sorted(meanings)}"
        widest = max(row["meaning"]["right"] for row in said["rows"])
        start = min(row["key"]["left"] for row in said["rows"])
        assert near(widest - start, said["inside"]), (
            f"the card keeps {said['inside']} px for rows {widest - start} px wide"
        )
        tops = [label["box"]["top"] for label in said["labels"]]
        assert tops == sorted(tops), f"the labels aren't in the card's order: {tops}"


# Makes the page's second group two groups of one row each, so that three stand in a list
# whose first is longer than the other two together, on a page that wrote two.
THREE_GROUPS = """() => {
  const [, second] = document.querySelectorAll("#keys .groups > section");
  const third = second.cloneNode(true);
  for (const group of [second, third]) {
    for (const row of [...group.querySelectorAll("dl > div")].slice(1)) {
      row.remove();
    }
  }
  second.after(third);
}"""


def test_two_groups_in_a_column_stand_close_beside_a_longer_group(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, HIS_SIZES[1]) as page:
        page.evaluate(THREE_GROUPS)
        page.evaluate(SETTLED)
        said = page.evaluate(MEASURED)
        first, second, third = said["groups"]
        assert near(second["top"], first["top"]), "the second group doesn't start a column"
        assert near(third["left"], second["left"]), "the third group isn't under the second"
        assert first["bottom"] > third["bottom"], "the first group isn't the longest column"
        assert near(third["top"] - second["bottom"], said["apart"]), (
            f"the third group starts {third['top'] - second['bottom']} px under the second, "
            f"not {said['apart']}"
        )


# How much of the window's width the root keeps back, as for a scrollbar.
KEPT_BACK = "() => innerWidth - document.documentElement.getBoundingClientRect().width"


def test_the_groups_fit_what_a_scrollbars_room_leaves_of_the_window(served: str) -> None:
    """The root keeps a scrollbar's room, drawn or not, and the card stands in what is left.

    Fitted to the window whole, the groups run out of the card sideways, or wrap in it, at
    the few widths where they fit the one and not the other, so every width is tried from
    all three side by side down to all three under one another.
    """
    with drawing_its_scrollbars() as browser, opened_at(browser, served, HIS_SIZES[1]) as page:
        page.evaluate(THREE_GROUPS)
        assert page.evaluate(KEPT_BACK) > 0, "the root keeps no room back, so nothing is tried"
        shapes = set()
        for wide in range(960, 560, -7):
            page.set_viewport_size({"width": wide, "height": HIS_SIZES[1][1]})
            page.evaluate(SETTLED)
            said = page.evaluate(MEASURED)
            room, rows = said["rowsWide"]
            assert rows <= room, f"at {wide} px the rows are {rows} px wide in {room}"
            tops = {round(group["top"]) for group in said["groups"]}
            shape = "stacked" if said["stacked"] else "columned" if said["columned"] else ""
            assert shape or len(tops) == 1, f"at {wide} px the groups wrap, told no shape"
            shapes.add(shape)
        assert shapes == {"", "columned", "stacked"}, f"the widths tried show only {shapes}"


def test_the_look_is_three_words_the_worn_one_strong_over_a_rule(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        said = page.evaluate(MEASURED)
        looks = said["looks"]
        assert [look["says"] for look in looks] == WORDS, f"the look says {looks}"
        last = max(row["meaning"]["bottom"] for row in said["rows"])
        assert said["look"]["top"] >= last, "the look isn't the card's last line"
        for look in looks:
            assert look["boxed"] == [0, 0, 0], f"{look['says']} is boxed: {look['boxed']}"
            if look["worn"]:
                assert same_ink(look["type"]["ink"], said["strong"]), (
                    f"the worn look's ink is {look['type']['ink']}, not the strongest"
                )
                assert "underline" in look["under"], "nothing is drawn under the worn look"
                assert same_ink(look["underInk"], said["tint"]), (
                    f"the rule under the worn look is {look['underInk']}, not the page's tint"
                )
            else:
                assert same_ink(look["type"]["ink"], said["text"]), (
                    f"{look['says']} is in {look['type']['ink']}, not the words' ink"
                )
                assert look["under"] == "none", f"a look not worn is underlined: {look['says']}"
        assert [look["says"] for look in looks if look["worn"]] == ["System"], (
            "the look worn before any is chosen isn't the system's"
        )


def test_under_a_finger_each_look_is_a_whole_target_reaching_no_neighbours_word(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[0]) as page:
        fingered(page)
        said = page.evaluate(MEASURED)
        looks, least = said["looks"], said["target"]
        for look in looks:
            reach = look["target"]
            tall, wide = reach["bottom"] - reach["top"], reach["right"] - reach["left"]
            assert tall >= least - HAIR, f"{look['says']} is a target {tall} px tall, under {least}"
            assert wide >= least - HAIR, f"{look['says']} is a target {wide} px wide, under {least}"
        for one, next_one in itertools.pairwise(looks):
            assert one["target"]["right"] <= next_one["word"]["left"], (
                f"the target of {one['says']} reaches the word {next_one['says']}"
            )
            assert next_one["target"]["left"] >= one["word"]["right"], (
                f"the target of {next_one['says']} reaches the word {one['says']}"
            )
            assert one["target"]["right"] <= next_one["target"]["left"] + HAIR, (
                f"the targets of {one['says']} and {next_one['says']} lie over one another"
            )


def test_in_a_short_window_the_rows_scroll_inside_and_the_look_stays_in_sight(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SHORT) as page:
        said = page.evaluate(MEASURED)
        card, (_, tall) = said["card"], said["window"]
        rows, room, _ = said["rowsRoom"]
        assert room > rows, f"the window isn't too short for the rows: {room} px in {rows}"
        assert card["top"] >= said["inset"] - WITHIN, f"the card starts {card['top']} px down"
        assert said["look"]["bottom"] <= min(card["bottom"], tall), "the look is out of sight"
        page.mouse.move(card["left"] + card["width"] / 2, card["top"] + card["height"] / 3)
        page.mouse.wheel(0, room)
        expect(page.locator("#keys .groups"), "the rows didn't scroll").not_to_have_js_property(
            "scrollTop", 0
        )
        # A wheel turned on with the rows at their end is the card's still, and never the
        # page's behind it.
        page.mouse.wheel(0, room)
        page.wait_for_timeout(HANDED_ON_MS)
        now = page.evaluate(MEASURED)
        assert now["scrolled"] == said["scrolled"], (
            f"the page scrolled behind the card, from {said['scrolled']} to {now['scrolled']}"
        )
        assert now["look"] == said["look"], "the look moved as the rows scrolled"


@pytest.mark.parametrize("look", LOOKS)
def test_each_ink_reads_on_the_cards_ground(browser: Browser, served: str, look: str) -> None:
    with opened_at(browser, served, SIZES[-1], look) as page:
        said = page.evaluate(MEASURED)
        # The least the cloudy ground can be is itself over the page's own.
        ground = over(said["ground"], said["pageGround"])
        unworn = next(each for each in said["looks"] if not each["worn"])
        inks: list[tuple[str, Any, float]] = [
            ("a key", said["key"]["ink"], READ),
            ("a meaning", said["meaning"]["ink"], READ),
            ("a label", said["labels"][0]["type"]["ink"], LABEL),
            ("a look not worn", unworn["type"]["ink"], LABEL),
        ]
        for what, ink, least in inks:
            reads, size = ratio(ink, ground), lightness_contrast(ink, ground)
            assert reads >= RATIO, f"{what} reads at {reads:.2f} to 1 in the {look} look"
            assert size >= least, f"{what} reads at Lc {size:.0f} in the {look} look, under {least}"


def test_less_transparency_gives_the_ground_whole(browser: Browser, served: str) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        less_shows_through(page)
        said = page.evaluate(MEASURED)
        assert same_ink(said["ground"], said["deepest"]), (
            f"the ground still shows through: {said['ground']} for {said['deepest']}"
        )
        assert said["blur"] == "none", f"the page is still blurred under it: {said['blur']}"


def test_forced_colours_keep_the_cards_edge(browser: Browser, served: str) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        page.emulate_media(forced_colors="active")
        said = page.evaluate(MEASURED)
        assert min(said["edge"]) > 0, f"the card lost its edge: {said['edge']}"
        assert said["edgeInk"][3] == WHOLE, f"the card's edge isn't drawn whole: {said['edgeInk']}"
        assert not same_ink(said["edgeInk"], said["ground"]), "the edge is the ground's colour"


def test_the_card_comes_and_goes_without_moving_for_less_motion(
    browser: Browser, served: str
) -> None:
    with opened_at(browser, served, SIZES[-1]) as page:
        usual = page.evaluate(MEASURED)
        assert usual["coming"] != "none", "the card comes all at once for every reader"
        page.emulate_media(reduced_motion="reduce")
        said = page.evaluate(MEASURED)
        assert said["coming"] == "none", f"the card still rises as it comes: {said['coming']}"
        assert said["going"] == "0s", f"the card still fades as it goes: {said['going']}"


def test_the_heads_keys_shows_the_list_with_no_script(browser: Browser, served: str) -> None:
    """The head's control is the browser's own, so a page whose script never ran lists its keys."""
    context = browser.new_context(java_script_enabled=False)
    try:
        page = context.new_page()
        page.goto(served)
        page.locator(KEYS).click()
        expect(
            page.locator("#keys"), "the head's Keys showed nothing with no script"
        ).to_be_visible()
        expect(page.locator("#keys dt"), "the list names no key").not_to_have_count(0)
        # The look is drawn by the script that makes it act, so none is shown that does nothing.
        expect(page.locator("#keys input"), "a look that can't act is shown").to_have_count(0)
    finally:
        context.close()


def test_a_reader_of_the_screen_is_told_the_lists_name_and_that_a_key_showed_it(
    browser: Browser, served: str
) -> None:
    def keys_control(page: Page) -> dict[str, Any]:
        return next(each for each in heard(page) if each["name"] == "Keys ?")

    with opened_at(browser, served, SIZES[-1], first=stands_live) as page:
        # The page at rest keeps the one line that speaks which it wrote itself.
        line = page.locator(".keylist-said")
        expect(line, "a line that speaks for the list stands with no list up").to_have_count(0)
        assert keys_control(page)["expanded"] is False, "Keys says its list is shown at rest"
        page.keyboard.press("?")
        expect(line, "nothing said a key showed the list").to_have_text(SAID)
        expect(line, "what says the list came isn't a status").to_have_role("status")
        regions = [each["name"] for each in heard(page) if each["role"] == "region"]
        assert regions == ["Keys"], f"the list isn't one region named Keys: {regions}"
        assert keys_control(page)["expanded"] is True, "Keys doesn't say its list is shown"
        page.keyboard.press("?")
        expect(line, "the line still says the list is shown").to_have_count(0)
        assert keys_control(page)["expanded"] is False, "Keys says its list is shown still"
        # Keys pressed says itself that it showed something, so nothing is said twice.
        page.locator(KEYS).click()
        is_open(page, "a press on Keys didn't show the list")
        page.evaluate(SETTLED)
        expect(line, "a press on Keys was said a second time").to_have_count(0)
