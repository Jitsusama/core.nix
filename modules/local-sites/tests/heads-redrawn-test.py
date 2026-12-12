"""The heads gate passes the head a redrawn page opens with and names each way one strays.

A redrawn page's head is its mark's line, holding the two ways out of the
page, and a find between them where the page finds by name, then the title
and one sentence, with the page's one status at its foot (heads.py's
`REDRAWN_PARTS`). The head written here is the case the
gate must pass; each other case changes one thing about it and expects the
one line saying what to change back. What a browser reads of any head is
heads-test.py's.
"""

import sys
from typing import TYPE_CHECKING

import heads
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path

LINK = '<link rel="stylesheet" href="../local-sites/kit/quiet-head.css">'

# The head a redrawn page opens with, as Code writes it.
MARK = '<svg viewBox="0 0 56 40" aria-hidden="true"><path d="M3 30h50"/></svg>'
KEYS = (
    '<button type="button" class="way-keys" aria-haspopup="dialog" commandfor="keys"'
    ' command="show-modal">Keys <kbd>?</kbd></button>'
)
HEAD = f"""<header class="page-head">
  <p class="crest-line">
    <span class="crest-mark">{MARK}</span>
    <span class="out">
      <a class="way-home" href="../">Your Sites</a>
      {KEYS}
    </span>
  </p>
  <h1 id="title">Your Code, <em>Growing</em></h1>
  <p class="purpose">Every repository on this machine, by what is growing in it.</p>
</header>"""

FOOT = (
    '<p class="foot"><span class="dot" aria-hidden="true"></span>'
    '<span id="asof" role="status">Reaching the daemon.</span></p>'
)


def page(head: str = HEAD, foot: str = FOOT) -> str:
    """Give a page linking the redrawn head's sheet, opening with `head`, ending on `foot`."""
    opened = f"<!doctype html><html><head>{LINK}</head><body>"
    return f"{opened}{head}<main></main>{foot}</body></html>"


def changed(old: str, new: str) -> str:
    """Give the page with `old` in its head changed to `new`, which the head must hold."""
    assert old in HEAD, f"the redrawn head no longer holds {old!r}"
    return page(HEAD.replace(old, new, 1))


def faults(markup: str) -> list[str]:
    """Say what the gate finds in `markup`, held to the redrawn head."""
    return heads.page_faults(markup, redrawn=True)


def test_the_redrawn_head_passes() -> None:
    """The head a redrawn page writes passes, with its foot."""
    assert faults(page()) == []


def test_a_redrawn_head_is_not_the_first_head() -> None:
    """A page wearing the redrawn head and not named redrawn is held to the first, and fails."""
    found = heads.page_faults(page())
    assert found[0] == heads.NO_SHEET, "the redrawn head's sheet passed as the first's"
    wanted = 'its head holds <p class="crest-line">, <h1>, <p class="purpose">'
    assert found[1].startswith(wanted), f"the redrawn head passed as the first: {found}"


def test_a_redrawn_page_links_the_sheet_of_the_head_it_wears() -> None:
    """A page named redrawn that links the first head's sheet is told the one to link."""
    first = page().replace("quiet-head.css", "head.css")
    wanted = heads.NO_SHEET.replace("head.css", "quiet-head.css")
    assert faults(first) == [wanted], "the first head's sheet passed on a redrawn page"


def test_the_first_head_is_not_a_redrawn_head() -> None:
    """A page named redrawn that keeps the first head is told the parts to hold."""
    first = (
        '<header class="page-head"><button class="help">?</button>'
        '<p class="eyebrow">a</p><h1>T</h1><p class="lede">l</p>'
        '<p class="standing"><span role="status">s</span></p></header>'
    )
    found = faults(page(first))
    wanted = 'hold <p class="crest-line">, <h1>, <p class="purpose">, in that order'
    assert any(wanted in fault for fault in found), found


@pytest.mark.parametrize(
    ("old", "new"),
    [
        # A part more: the line above the title the redrawn head was drawn to end.
        ("<h1", '<p class="eyebrow">the grove</p><h1'),
        # A part fewer.
        ('<p class="purpose">Every repository on this machine, by what is growing in it.</p>', ""),
        # Out of order.
        ("</header>", '<p class="crest-line"></p></header>'),
    ],
)
def test_a_redrawn_head_holds_its_three_parts_in_order(old: str, new: str) -> None:
    """The mark's line, the title and the sentence, in that order and nothing else."""
    found = faults(changed(old, new))
    assert any("in that order and nothing else" in fault for fault in found), found


@pytest.mark.parametrize(
    ("old", "new"),
    [
        # No way home, or one that goes elsewhere or says nothing.
        ('<a class="way-home" href="../">Your Sites</a>', ""),
        ('href="../"', 'href="/"'),
        (">Your Sites<", "><"),
        # The list of keys opened by a script alone, or by a link.
        (' commandfor="keys" command="show-modal"', ""),
        ('command="show-modal"', 'command="show-popover"'),
        # Its key written as a letter, or not at all, or the word left out.
        ("Keys <kbd>?</kbd>", "Keys ?"),
        ("Keys <kbd>?</kbd>", "Keys"),
        ("Keys <kbd>?</kbd>", "<kbd>?</kbd>"),
        # A third control on the line, or the two the other way round.
        ("</span>\n  </p>", '<button type="button">Look</button></span>\n  </p>'),
        ('<a class="way-home" href="../">Your Sites</a>', '<button class="way-home">Home</button>'),
    ],
)
def test_the_marks_line_holds_the_two_ways_out(old: str, new: str) -> None:
    """Home as a link one folder up, then the list of keys, opened by the browser's own command."""
    assert faults(changed(old, new)) == [heads.WAYS]


# The find a page that finds by name writes between home and the keys, as the network page
# does: a word with its key, and beside it, unshown until it is asked for, what is typed.
FIND = '<button type="button" class="way-find">Find <kbd>/</kbd></button>'
FINDING = (
    '<span class="finding" hidden><label><i>find</i> <input type="search"></label>'
    ' <button type="button" class="find-stop"><kbd>esc</kbd></button></span>'
)
HOME = '<a class="way-home" href="../">Your Sites</a>'


def test_a_find_may_stand_between_home_and_the_keys() -> None:
    """A page that finds by name says so on the mark's line, what is typed unshown beside it."""
    assert faults(changed(HOME, f"{HOME}\n      {FIND}")) == []
    assert faults(changed(HOME, f"{HOME}\n      {FIND}\n      {FINDING}")) == []


@pytest.mark.parametrize(
    ("old", "new"),
    [
        # Before home, after the keys, or twice.
        (HOME, f"{FIND}{HOME}"),
        (KEYS, f"{KEYS}{FIND}"),
        (HOME, f"{HOME}{FIND}{FIND}"),
        # Its key written as a letter, or not at all, or another word or key.
        (HOME, HOME + FIND.replace("<kbd>/</kbd>", "/")),
        (HOME, HOME + FIND.replace(" <kbd>/</kbd>", "")),
        (HOME, HOME + FIND.replace("Find", "Search")),
        (HOME, HOME + FIND.replace("<kbd>/</kbd>", "<kbd>f</kbd>")),
        # What is typed shown at rest, which is a fourth control on the line.
        (HOME, HOME + FIND + FINDING.replace(" hidden", "")),
    ],
)
def test_a_find_on_the_marks_line_is_held_to_its_place_and_its_key(old: str, new: str) -> None:
    """The find is one word and its key, between home and the keys, and nothing typed at rest."""
    assert faults(changed(old, new)) == [heads.WAYS]


def test_nothing_in_a_redrawn_head_is_live() -> None:
    """The sentence never moves, and a status in the head would speak it whole."""
    found = faults(changed('<p class="purpose">', '<p class="purpose" role="status">'))
    assert found == [
        "1 more of its head speaks as it changes: only the standing line's status may be live"
    ]


@pytest.mark.parametrize(
    "foot",
    [
        # None, two, or one before the head.
        "",
        FOOT + FOOT,
        # Nothing live in it, two live, or one that cuts in.
        FOOT.replace(' role="status"', ""),
        FOOT.replace('aria-hidden="true"', 'role="status"'),
        FOOT.replace('role="status"', 'role="alert"'),
        FOOT.replace('role="status"', 'role="status" aria-live="assertive"'),
        # The whole line live, which would speak its dot.
        FOOT.replace('<p class="foot">', '<p class="foot" aria-live="polite">'),
        # Unheard.
        FOOT.replace('<p class="foot">', '<p class="foot" aria-hidden="true">'),
    ],
)
def test_a_redrawn_page_ends_on_its_one_status(foot: str) -> None:
    """When the page was read is one polite status in one foot, heard."""
    assert faults(page(foot=foot)) == [heads.FOOT]


def test_a_foot_inside_or_before_the_head_is_named() -> None:
    """The foot comes after the head, as its name says, and never inside it."""
    before = page().replace(HEAD, FOOT + HEAD).replace("</main>" + FOOT, "</main>")
    assert heads.FOOT in faults(before)
    inside = page(HEAD.replace("</header>", FOOT + "</header>"), "")
    assert heads.FOOT in faults(inside)


@pytest.fixture
def judged(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> Callable[..., tuple[int, list[str]]]:
    """Run the gate over pages, each written to a file, with those redrawn named."""

    def judge(redrawn: str, **pages: str) -> tuple[int, list[str]]:
        named = []
        for name, markup in pages.items():
            path = tmp_path / f"{name}.html"
            path.write_text(markup)
            named.append(f"{name}={path}")
        # As heads.nix writes it, each list one word however short.
        monkeypatch.setattr(sys, "argv", ["heads.py", "--waiting=", f"--redrawn={redrawn}", *named])
        code = heads.main()
        return code, capsys.readouterr().out.splitlines()

    return judge


def test_a_page_named_redrawn_is_held_to_the_redrawn_head(
    judged: Callable[..., tuple[int, list[str]]],
) -> None:
    """Named, the redrawn head passes; not named, the same page is held to the first."""
    assert judged("Code", Code=page()) == (0, [])
    code, said = judged("", Code=page())
    assert code == 1, said
    assert said[0] == f"Code: {heads.NO_SHEET}", said
    assert said[1].startswith("Code: its head holds"), said


def test_a_redrawn_name_no_page_answers_to_is_named(
    judged: Callable[..., tuple[int, list[str]]],
) -> None:
    """A page that's gone, or misspelt, can't stay on the list unseen."""
    assert judged("Cod", Code=page()) == (
        1,
        [
            "Cod is said to be redrawn, but isn't a live page here",
            *[f"Code: {fault}" for fault in heads.page_faults(page())],
        ],
    )


if __name__ == "__main__":
    sys.exit(pytest.main([__file__]))
