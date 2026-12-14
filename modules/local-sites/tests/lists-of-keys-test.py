"""Every redrawn page writes its list of keys as the kit's card, and only its keys.

The kit draws every page's list of keys as one card (kit/keylist.css) that a
browser shows as a popover, and its keylist.ts draws what every list ends
with, the look, and what says the list to a reader of the screen. So a page
writes its keys and nothing else: one `<div class="keylist" id="keys" popover>`
holding its groups of rows. A list written as a dialog would dim the page and
take focus; a look or a way out written by hand would be drawn twice or do
nothing; and a row for "?" or F1 says what the head's own control already
says. Escape puts every list away, which needs no row either; a page whose
Escape does something of its own says that, so a row for it is the page's to
judge. What a browser does with the card is the
machines' page's to show (modules/system/site/tests/keys-live-test.py); this
reads each redrawn page's own markup, which heads.nix names in
REDRAWN_PAGES, so no page's list goes unread.
"""

import json
import os
import sys
from pathlib import Path

import heads
import pytest

# Each redrawn page's markup, by the name the page is known by (heads.nix's `redrawn`).
PAGES: dict[str, str] = json.loads(os.environ["REDRAWN_PAGES"])

# What a redrawn page's list of keys is, for a person to write it so.
LIST = (
    'write its list of keys as one <div class="keylist" id="keys" popover> holding one'
    ' <div class="groups"> of <section>s, each a <dl> of rows under an <h3> or none: the kit'
    " draws it as its card, which takes no focus and dims nothing"
)

# What a list holds that the kit draws for every page.
DRAWN = (
    "leave the look, the list's name and any way out of it to the kit, which draws them for"
    " every page: write no control, field, form or <h2> in the list"
)

# What a list spends a row on that every list answers.
UNSAID = (
    'take out the row that only names "?" or F1: the head\'s control shows the list and'
    " says its key"
)

# The keys no row is spent on, as a page might write them.
EVERY_LISTS = {"?", "F1"}

# A list as a redrawn page writes its own.
CARD = (
    '<div class="keylist" id="keys" popover><div class="groups"><section><h3>Getting Around</h3>'
    "<dl><div><dt><kbd>j</kbd> <kbd>k</kbd></dt><dd>Step down or up a row</dd></div></dl>"
    "</section></div></div>"
)


def rows_of(card: heads.Element) -> list[list[str]]:
    """Give the keys each row of `card` names, a row being one <dt>."""
    return [
        [key.words().strip() for key in term.within() if key.tag == "kbd"]
        for term in card.within()
        if term.tag == "dt"
    ]


def list_faults(markup: str) -> list[str]:
    """Say what `markup` must change for its list of keys to be the kit's card, or nothing."""
    page = heads.read(markup)
    # What a template keeps is no part of the page until a script copies it in, so a list
    # there isn't the page's.
    lists = [element for element in page.written() if element.attributes.get("id") == "keys"]
    if len(lists) != 1:
        return [LIST]
    card = lists[0]
    held = card.within()
    groups = [element for element in held if "groups" in element.classes()]
    is_card = card.tag == "div" and "keylist" in card.classes() and "popover" in card.attributes
    rows = rows_of(card)
    if not (is_card and len(groups) == 1 and groups[0].parent is card and rows):
        return [LIST]
    faults = []
    if any(element.tag in {"button", "input", "form", "select", "a", "h2"} for element in held):
        faults.append(DRAWN)
    if any(keys and all(key in EVERY_LISTS for key in keys) for keys in rows):
        faults.append(UNSAID)
    return faults


def test_every_redrawn_pages_list_of_keys_is_the_kits_card() -> None:
    """Each page heads.nix names as redrawn writes its list so, and none goes unread."""
    assert PAGES, "heads.nix names no redrawn page, so no list of keys was read"
    faults = [
        f"{name}: {fault}"
        for name, path in sorted(PAGES.items())
        for fault in list_faults(Path(path).read_text())
    ]
    assert faults == [], "\n".join(faults)


def test_a_card_of_keys_passes() -> None:
    """The list a redrawn page writes passes, inside a page as on its own."""
    assert list_faults(CARD) == [], "the kit's card was told to change"
    page = f"<!doctype html><html><body><main></main>{CARD}</body></html>"
    assert list_faults(page) == [], "a page's card was told to change"
    unlabelled = CARD.replace("<h3>Getting Around</h3>", "")
    assert list_faults(unlabelled) == [], "a group with no label was refused"


@pytest.mark.parametrize(
    "markup",
    [
        # It is a dialog, which dims the page and takes focus.
        CARD.replace("<div class", "<dialog class", 1).replace("</div></div>", "</div></dialog>"),
        # It isn't the card the kit draws, or the browser isn't asked to show it.
        CARD.replace("keylist", "keypanel"),
        CARD.replace(" popover", ""),
        # Its rows stand in no groups, or it names no key.
        CARD.replace(' class="groups"', ""),
        CARD.replace("<dt><kbd>j</kbd> <kbd>k</kbd></dt>", ""),
        # Two answer to the name, so which one shows isn't known.
        CARD + CARD,
        # The page has none.
        "<main></main>",
    ],
)
def test_a_list_that_isnt_the_card_is_told_how_to_be(markup: str) -> None:
    """A dialog, another class, no popover, no groups, written twice or missing is named."""
    assert list_faults(markup) == [LIST], f"{markup!r} passed as the kit's card"


@pytest.mark.parametrize(
    "held",
    [
        '<div class="look"><label><input type="radio" name="theme" value="dark">Dark</label></div>',
        '<form method="dialog"><button type="submit">Close</button></form>',
        "<h2>Keys</h2>",
    ],
    ids=["a look", "a way out", "a name"],
)
def test_what_the_kit_draws_is_refused_in_a_pages_list(held: str) -> None:
    """A look, a way out or a name written by hand is drawn twice, or does nothing."""
    written = CARD.replace("</div></div>", f"</div>{held}</div>")
    assert list_faults(written) == [DRAWN], f"{held!r} passed in a page's list"


@pytest.mark.parametrize("keys", [["?"], ["F1"], ["?", "F1"]])
def test_a_row_for_a_key_every_list_answers_is_refused(keys: list[str]) -> None:
    """A row that only names the list's own keys says what needs no saying."""
    caps = " ".join(f"<kbd>{key}</kbd>" for key in keys)
    row = f"<div><dt>{caps}</dt><dd>This list</dd></div>"
    assert list_faults(CARD.replace("</dl>", f"{row}</dl>")) == [UNSAID], f"{keys} passed"
    own = "<div><dt><kbd>Esc</kbd></dt><dd>Let go of the cell the keys hold</dd></div>"
    assert list_faults(CARD.replace("</dl>", f"{own}</dl>")) == [], "a page's own Escape failed"


def test_a_list_only_a_template_keeps_is_not_the_pages() -> None:
    """A template's content is in no page until a script copies it, so it satisfies nothing."""
    kept = f"<main></main><template>{CARD}</template>"
    assert list_faults(kept) == [LIST], "a list no page holds passed as the page's own"
    beside = f"{CARD}<template>{CARD}</template>"
    assert list_faults(beside) == [], "a page's one list was counted twice for a template's copy"


if __name__ == "__main__":
    sys.exit(pytest.main([__file__]))
