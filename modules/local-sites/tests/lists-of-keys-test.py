"""Every redrawn page's list of keys asks to hold focus itself, and nothing else there does.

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
may take focus as the page loads, which what a dialog written open or a
popover its own style shows holds does as surely as what stands outside
one. Biome's rule is off by a pattern of paths and the redrawn pages are
named in a list, so a page the pattern matches and the list lacks would be
read by neither. This reads biome.jsonc for each pattern its rule is off
for, and every page of markup in the tree one matches, redrawn or not:
heads.nix hands it the tree's markup at its own paths beside those
settings (AUTOFOCUS_TREE).
"""

import glob
import json
import os
import re
import sys
from pathlib import Path

import heads
import pytest

# Each redrawn page's markup, by the name the page is known by (heads.nix's `redrawn`).
PAGES: dict[str, str] = json.loads(os.environ["REDRAWN_PAGES"])

# Every page of markup in the tree, at its path from the repository's root, and biome.jsonc.
TREE = os.environ.get("AUTOFOCUS_TREE")

# What a redrawn page's list of keys is, for a person to write it so.
LIST = (
    'write its list of keys as one <dialog class="keypanel" id="keys" autofocus>, so the'
    " list holds focus itself when it opens and none of its controls is ringed"
)

# What a page must change where something bears autofocus that the page shows as it loads.
STRAY = (
    "take autofocus off what no dialog written shut and no popover not yet shown holds: it"
    " takes focus as the page loads, from wherever the reader was"
)

# A list of keys that asks, as each redrawn page writes its own.
ASKING = '<dialog class="keypanel" id="keys" aria-labelledby="keys-title" autofocus></dialog>'


def opened_later(element: heads.Element) -> bool:
    """Say whether `element` is shown only once something is opened.

    It is where it is, or stands in, a dialog written shut or a popover the page
    doesn't show: one written open, or shown by its own style, is there as the page
    loads, and what it holds takes focus then.
    """
    held: heads.Element | None = element
    while held is not None:
        shut = held.tag == "dialog" and "open" not in held.attributes
        if shut or ("popover" in held.attributes and held.hides()):
            return True
        held = held.parent
    return False


def stray_faults(page: heads.Element) -> list[str]:
    """Say whether anything `page` holds takes focus as it loads, wherever it is written."""
    stray = any(
        "autofocus" in element.attributes and not opened_later(element) for element in page.every()
    )
    return [STRAY] if stray else []


def list_faults(markup: str) -> list[str]:
    """Say what `markup` must change for its list of keys alone to ask for focus, or nothing."""
    page = heads.read(markup)
    # What a template keeps is no part of the page until a script copies it in, so a list
    # there isn't the page's.
    lists = [
        element
        for element in page.written()
        if element.tag == "dialog" and element.attributes.get("id") == "keys"
    ]
    asks = (
        len(lists) == 1 and "keypanel" in lists[0].classes() and "autofocus" in lists[0].attributes
    )
    return ([] if asks else [LIST]) + stray_faults(page)


def turned_off(part: object) -> bool:
    """Say whether `part` of Biome's settings turns its rule against autofocus off."""
    for key in ("linter", "rules", "a11y", "noAutofocus"):
        part = part.get(key) if isinstance(part, dict) else None
    return part == "off"


def unguarded(settings: str) -> list[str]:
    """Give each pattern of paths `settings`, Biome's own, turns its autofocus rule off for.

    Biome's settings are JSON with comments, each on lines of its own. A rule off
    for every file is every path's. A pattern that takes paths away, by a leading
    `!`, is left out: this then reads a page Biome guards too, which costs nothing.
    """
    bare = "\n".join(line for line in settings.splitlines() if not line.lstrip().startswith("//"))
    read = json.loads(bare)
    everywhere = ["**"] if turned_off(read) else []
    named = [
        str(pattern)
        for override in read.get("overrides", [])
        if turned_off(override)
        for pattern in override.get("includes", [])
        if not str(pattern).startswith("!")
    ]
    return everywhere + named


def let_through(root: Path) -> dict[str, str]:
    """Give each page of markup under `root` its biome.jsonc lets bear autofocus, by its path."""
    patterns = [
        re.compile(glob.translate(pattern, recursive=True, include_hidden=True))
        for pattern in unguarded((root / "biome.jsonc").read_text())
    ]
    pages = sorted(page.relative_to(root).as_posix() for page in root.rglob("*.html"))
    return {
        page: (root / page).read_text()
        for page in pages
        if any(pattern.match(page) for pattern in patterns)
    }


def test_every_redrawn_pages_list_of_keys_asks_to_hold_focus() -> None:
    """Each page heads.nix names as redrawn writes its list so, and none goes unread."""
    assert PAGES, "heads.nix names no redrawn page, so no list of keys was read"
    faults = [
        f"{name}: {fault}"
        for name, path in sorted(PAGES.items())
        for fault in list_faults(Path(path).read_text())
    ]
    assert faults == [], "\n".join(faults)


def test_no_page_biome_lets_bear_autofocus_takes_focus_as_it_loads() -> None:
    """Each page the rule is off for is read here, redrawn or not, so none is under neither."""
    assert TREE is not None, (
        "heads.nix hands this gate no tree to read (AUTOFOCUS_TREE), so a page biome.jsonc "
        "lets bear autofocus and heads.nix doesn't name redrawn is read by neither"
    )
    pages = let_through(Path(TREE))
    assert pages, (
        "biome.jsonc turns its rule against autofocus off for no page in the tree, though "
        "every redrawn page's list bears it: this gate no longer reads the settings as Biome does"
    )
    faults = [
        f"{path}: {fault}"
        for path, markup in pages.items()
        for fault in stray_faults(heads.read(markup))
    ]
    assert faults == [], "\n".join(faults)


def test_a_page_the_rule_is_off_for_is_read_whether_or_not_it_is_redrawn(tmp_path: Path) -> None:
    """The pages read are those Biome's own patterns match, and no other."""
    settings = """{
  // The first is off for the sites' pages, the second sets no rule, the third is off for
  // all but one folder's.
  "overrides": [
    {
      "includes": ["modules/*/site/index.html"],
      "linter": { "rules": { "a11y": { "noAutofocus": "off" } } }
    },
    { "includes": ["**/*.json"], "formatter": { "enabled": true } },
    {
      "includes": ["docs/**", "!docs/kept/**"],
      "linter": { "rules": { "a11y": { "noAutofocus": "off" } } }
    }
  ]
}"""
    assert unguarded(settings) == ["modules/*/site/index.html", "docs/**"]
    assert unguarded('{ "linter": { "rules": { "a11y": { "noAutofocus": "off" } } } }') == ["**"]
    (tmp_path / "biome.jsonc").write_text(settings)
    read = ["modules/harbour/site/index.html", "docs/tern/deep/page.html", "docs/kept/page.html"]
    unread = ["modules/harbour/site/notes.html", "modules/harbour/site/deep/index.html", "a.html"]
    for page in read + unread:
        (tmp_path / page).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / page).write_text(f"<main><input autofocus></main><!-- {page} -->")
    found = let_through(tmp_path)
    assert sorted(found) == sorted(read), f"the pages read were {sorted(found)}"
    assert all(page in markup for page, markup in found.items()), "a page was read as another"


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
    shut = f'<dialog><div popover style="display: block"><input autofocus></div></dialog>{ASKING}'
    assert list_faults(shut) == [], "a field shown only once its dialog opens was refused"


@pytest.mark.parametrize(
    "page",
    [
        f"<dialog open><input autofocus></dialog>{ASKING}",
        f'<div popover style="display: block"><input autofocus></div>{ASKING}',
        ASKING.replace("<dialog ", "<dialog open "),
    ],
    ids=["a dialog written open", "a popover its own style shows", "the list written open"],
)
def test_autofocus_in_what_the_page_shows_as_it_loads_is_refused(page: str) -> None:
    """A dialog written open or a popover shown by its style is there before anything opens."""
    assert list_faults(page) == [STRAY], f"{page!r} passed, though it takes focus as it loads"


def test_a_list_only_a_template_keeps_is_not_the_pages() -> None:
    """A template's content is in no page until a script copies it, so it satisfies nothing."""
    kept = f"<main></main><template>{ASKING}</template>"
    assert list_faults(kept) == [LIST], "a list no page holds passed as the page's own"
    beside = f"{ASKING}<template>{ASKING}</template>"
    assert list_faults(beside) == [], "a page's one list was counted twice for a template's copy"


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
