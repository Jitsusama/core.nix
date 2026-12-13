"""Every redrawn page's list of keys asks to hold focus itself when it opens.

The kit draws a redrawn page's list of keys as a sheet opened to be read
(kit/quiet-head.css), and its keys.ts puts focus on a list whose markup
bears `autofocus`, as a browser that reads the attribute there does itself.
A list without it opens with focus on its first control, so a key or a look
nobody chose wears the ring. What a browser does with a list that asks is
the machines' page's to show (modules/system/site/tests/keys-live-test.py);
this reads each redrawn page's own markup, which heads.nix names in
REDRAWN_PAGES, so no page's list goes unread.

Biome's rule against autofocus allows it only on what a dialog or a popover
holds, never on the dialog itself, so it is off for these pages' markup
(biome.jsonc), and what it kept out is refused here: nothing else on a page
may take focus as the page loads.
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
    'write its list of keys as one <dialog class="keypanel" id="keys" autofocus>, so the'
    " list holds focus itself when it opens and none of its controls is ringed"
)

# What a page must change where something outside any dialog or popover bears autofocus.
STRAY = (
    "take autofocus off what stands outside a dialog or a popover: it takes focus as the"
    " page loads, from wherever the reader was"
)

# A list of keys that asks, as each redrawn page writes its own.
ASKING = '<dialog class="keypanel" id="keys" aria-labelledby="keys-title" autofocus></dialog>'


def opened_later(element: heads.Element) -> bool:
    """Say whether `element` is a dialog or a popover or stands in one, shown only once opened."""
    held: heads.Element | None = element
    while held is not None:
        if held.tag == "dialog" or "popover" in held.attributes:
            return True
        held = held.parent
    return False


def list_faults(markup: str) -> list[str]:
    """Say what `markup` must change for its list of keys alone to ask for focus, or nothing."""
    everything = heads.read(markup).every()
    lists = [
        element
        for element in everything
        if element.tag == "dialog" and element.attributes.get("id") == "keys"
    ]
    asks = (
        len(lists) == 1 and "keypanel" in lists[0].classes() and "autofocus" in lists[0].attributes
    )
    stray = any(
        "autofocus" in element.attributes and not opened_later(element) for element in everything
    )
    return ([] if asks else [LIST]) + ([STRAY] if stray else [])


def test_every_redrawn_pages_list_of_keys_asks_to_hold_focus() -> None:
    """Each page heads.nix names as redrawn writes its list so, and none goes unread."""
    assert PAGES, "heads.nix names no redrawn page, so no list of keys was read"
    faults = [
        f"{name}: {fault}"
        for name, path in sorted(PAGES.items())
        for fault in list_faults(Path(path).read_text())
    ]
    assert faults == [], "\n".join(faults)


def test_a_list_that_asks_passes() -> None:
    """The list a redrawn page writes passes, inside a page as on its own."""
    assert list_faults(ASKING) == [], "a list bearing autofocus was told to bear it"
    page = f"<!doctype html><html><body><main></main>{ASKING}</body></html>"
    assert list_faults(page) == [], "a page's list bearing autofocus was told to bear it"
    held = ASKING.replace("><", "><form><button autofocus>Close</button></form><")
    assert list_faults(held) == [], "autofocus on what the list holds was refused"


def test_autofocus_outside_a_dialog_or_a_popover_is_refused() -> None:
    """What takes focus as the page loads is named, and what waits to be opened isn't."""
    loads = f"<main><input autofocus></main>{ASKING}"
    assert list_faults(loads) == [STRAY], "a field taking focus as the page loads passed"
    waits = f"<div popover><input autofocus></div>{ASKING}"
    assert list_faults(waits) == [], "a field in a popover, focused once it opens, was refused"


@pytest.mark.parametrize(
    "markup",
    [
        # It doesn't ask.
        ASKING.replace(" autofocus", ""),
        # Only a control inside it asks, which is where the browser then puts focus.
        ASKING.replace(" autofocus", "").replace("><", "><button autofocus>Close</button><"),
        # It isn't the sheet the kit draws.
        ASKING.replace("keypanel", "panel"),
        # Two answer to the name, so which one opens isn't known.
        ASKING + ASKING,
        # The page has none.
        "<main></main>",
    ],
)
def test_a_list_that_doesnt_ask_is_told_how_to(markup: str) -> None:
    """A list without the attribute, of another class, written twice or missing is named."""
    assert list_faults(markup) == [LIST], f"{markup!r} passed as a list asking for focus"


if __name__ == "__main__":
    sys.exit(pytest.main([__file__]))
