"""The web-design skill's first probe (skill/gate.js), held to focus coming back after Escape.

The probe asks for the Keys list with ? from the page's first control, closes
it with Escape and asks that focus be back on that control. A page that draws
itself again on Escape, as The Well does, hands focus back to the same control
as a new element, so the probe counts a control drawn again with the same
tag, id, link, form name, input type, value, label and words as the same
one, a frame or two later too, whatever spaces its markup lays its words
out with; a page that keeps its control is held to that very element. Each
case opens a small page whose Escape keeps its control, draws it again or
loses it, runs the probe on it as a live page's test does, and reads whether
the probe got as far as asking for focus back and, when it says focus didn't
come back, where it says focus is and what sets that apart. More show the
list as a popover or a dialog the page never puts away itself, alone,
within another, slotted into one or with another up beside it, at rest or
shown after it, since the browser answers a real Escape for one and the
probe's made-up key reaches no browser. Each of those is first sent a real
Escape, through the browser's own input, and the probe is held to saying
the list stays just where that key left it up; where it stays, the probe
says what keeps it, and that the list is still over the page. The rule is
the one both probes share (skill/seen.js), so this holds the keys probe to
it too.
The probe's path comes from WEB_SKILL, as the check running this sets it,
and its browser and tab from probe_browser.py, loaded as a plugin.

Long because the forms of a list left to the browser are one table that one
test walks, and they and the focus cases share one probe, one way of drawing
a page and the words the probe answers with, which splitting them would copy
into each.
"""

import json
import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from probe_browser import text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("gate.js")
ORIGIN = "http://gate.test/"
# What the probe says while focus isn't back after Escape.
LOST = "focus didn't come back after Escape"
# What it says instead when it never gets as far as asking for focus back.
SHORT = ("Escape didn't close the Keys list", "a Keys list, headed Keys, that ? opens")
# What follows the first of those, since a list left up misleads whatever is run next.
OVER = ", so it's still over the page for every probe after this one"
SKIP = '<a class="skip" href="#main">Skip to the page</a>'
MENU = '<button aria-label="Menu"><svg viewBox="0 0 16 16"></svg></button>'
SEARCH = '<button aria-label="Search"><svg viewBox="0 0 16 16"></svg></button>'


def drawn(tab: Page, script: str) -> None:
    """Open a page drawn by `script`, every other request answered 404."""
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title></head>'
        f"<body><script>{script}</script>"
    )
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)


def probe(tab: Page, script: str) -> list[str]:
    """Run the probe on a page drawn by `script`."""
    drawn(tab, script)
    return list(tab.evaluate(PROBE))


def escaped(tab: Page, head: str, after: str, again: str | None = None) -> list[str]:
    """Probe a page holding `head`, whose Escape draws it all again and runs `after`.

    ? adds the Keys list to the page. Escape draws the whole page again,
    taking that list and every control with it, from `again` when given and
    `head` when not, then runs `after`, the script that hands focus to a
    control of the new page, or doesn't.
    """
    return probe(
        tab,
        f"""
          const draw = (head) => {{
            document.body.innerHTML =
              `<header>${{head}}</header><main id="main"><h1>A page</h1></main>`;
          }};
          draw({json.dumps(head)});
          document.addEventListener("keydown", (event) => {{
            if (event.key === "?") {{
              document.querySelector("main").insertAdjacentHTML("beforeend", "<h2>Keys</h2>");
            }} else if (event.key === "Escape") {{
              draw({json.dumps(head if again is None else again)});
              {after}
            }}
          }});
        """,
    )


def closed_in_place(tab: Page, head: str, after: str) -> list[str]:
    """Probe a page holding `head`, whose Escape takes off only the list and runs `after`."""
    return probe(
        tab,
        f"""
          document.body.innerHTML = `<header>{head}</header><main id="main"><h1>A page</h1></main>`;
          document.addEventListener("keydown", (event) => {{
            if (event.key === "?") {{
              document.querySelector("main").insertAdjacentHTML("beforeend", "<h2>Keys</h2>");
            }} else if (event.key === "Escape") {{
              document.querySelector("h2").remove();
              {after}
            }}
          }});
        """,
    )


# A Keys list the page shows on ? and never puts away itself: the markup that holds it,
# how the page shows it, what the page's own Escape does, and how the probe's reason
# begins where the list is left up. Whether a browser leaves it up on a real Escape is
# asked of the browser, case by case, and not written here.
CARD = '<div id="keys" popover{}><h2>Keys</h2></div>'
DIALOG = '<dialog id="keys"{}><h2>Keys</h2></dialog>'
WITHIN = '<dialog id="outer"{}><p>A sheet</p>{}</dialog>'
POPPED = '<div id="outer" popover><p>A sheet</p>{}</div>'
TIP = '<div id="tip" popover><p>A tip</p></div>'
AS_A_CARD = 'at("keys").showPopover();'
AS_A_SHEET = 'at("keys").showModal();'
BESIDE = 'at("keys").show();'
IN_A_SHEET = 'at("outer").showModal(); at("keys").showPopover();'
SHEET = 'at("outer").showModal(); '
POP = 'at("outer").showPopover(); '
THEN_A_TIP = ' at("tip").showPopover();'
# A layer a component keeps in its shadow root, made and shown once the list is up.
IN_A_SHADOW = (
    ' const kept = {}.attachShadow({{ mode: "open" }});'
    ' kept.innerHTML = "{}"; kept.firstChild.{}();'
)
HOST = 'at("host")'
# A host made in a frame's document and moved into the page: its shadow root is that frame's
# kind of ShadowRoot, not the page's.
FRAMED = (
    'document.body.appendChild(document.body.appendChild(document.createElement("iframe"))'
    '.contentDocument.createElement("div"))'
)
# A control a form answers with when asked for its parentNode, so a walk up through the form
# goes round between the two.
NAMED = '<input name="parentNode">'
# One a component makes with the list and never shows: no layer, though it is one's markup.
NEVER_SHOWN = (
    'at("host").attachShadow({ mode: "open" }).innerHTML = "<div popover><p>A tip</p></div>";'
)
# A component within a component: the host of that layer, itself in a shadow root.
DEEPER = (
    ' const outer = at("host").attachShadow({ mode: "open" }); outer.innerHTML = "<div></div>";'
)
REFUSED = "event.preventDefault();"
BY_THE_PAGE = "the page's own keydown refused the key"
MANUAL = "its popover is manual"
BY_NONE = 'its dialog is closedby="none"'
NOT_MODAL = "its dialog isn't modal"
CANCELLED = "its dialog refused the cancel"
ANOTHER = "another layer is up"
LEFT = {
    "a popover": (CARD.format(""), AS_A_CARD, "", ""),
    "a popover whose page refuses the key": (CARD.format(""), AS_A_CARD, REFUSED, BY_THE_PAGE),
    "a popover whose page refuses the key by its old number": (
        CARD.format(""),
        AS_A_CARD,
        "if (event.keyCode === 27) { event.preventDefault(); }",
        BY_THE_PAGE,
    ),
    "a popover the page takes off on the key": (
        CARD.format(""),
        AS_A_CARD,
        'at("keys").remove();',
        "",
    ),
    "a manual popover": (CARD.format('="manual"'), AS_A_CARD, "", MANUAL),
    "a hint popover": (CARD.format('="hint"'), AS_A_CARD, "", ""),
    "a modal dialog": (DIALOG.format(""), AS_A_SHEET, "", ""),
    "a modal dialog whose page refuses the key": (
        DIALOG.format(""),
        AS_A_SHEET,
        REFUSED,
        BY_THE_PAGE,
    ),
    "a modal dialog closed by none": (DIALOG.format(' closedby="none"'), AS_A_SHEET, "", BY_NONE),
    "a modal dialog that refuses its cancel": (
        DIALOG.format(' oncancel="event.preventDefault()"'),
        AS_A_SHEET,
        "",
        CANCELLED,
    ),
    "a dialog that isn't modal": (DIALOG.format(""), BESIDE, "", NOT_MODAL),
    "a dialog that isn't modal, closed by any": (DIALOG.format(' closedby="any"'), BESIDE, "", ""),
    "a dialog that isn't modal, closed by a request": (
        DIALOG.format(' closedby="closerequest"'),
        BESIDE,
        "",
        "",
    ),
    "a dialog that is a popover": (DIALOG.format(" popover"), AS_A_CARD, "", ""),
    "a dialog that is a manual popover": (
        DIALOG.format(' popover="manual"'),
        AS_A_CARD,
        "",
        MANUAL,
    ),
    "a popover in a dialog closed by none": (
        WITHIN.format(' closedby="none"', CARD.format("")),
        IN_A_SHEET,
        "",
        "",
    ),
    "a manual popover in a modal dialog": (
        WITHIN.format("", CARD.format('="manual"')),
        IN_A_SHEET,
        "",
        "",
    ),
    "a manual popover in a dialog closed by none": (
        WITHIN.format(' closedby="none"', CARD.format('="manual"')),
        IN_A_SHEET,
        "",
        MANUAL,
    ),
    "a manual popover in a manual popover": (
        f'<div id="outer" popover="manual"><p>A sheet</p>{CARD.format('="manual"')}</div>',
        POP + AS_A_CARD,
        "",
        MANUAL,
    ),
    "a popover with a manual popover up beside it": (
        CARD.format("") + '<div id="tip" popover="manual"><p>A note</p></div>',
        'at("tip").showPopover(); ' + AS_A_CARD,
        "",
        "",
    ),
    "a manual popover in a popover": (
        POPPED.format(CARD.format('="manual"')),
        POP + AS_A_CARD,
        "",
        "",
    ),
    "a dialog closed by none in a modal dialog": (
        WITHIN.format("", DIALOG.format(' closedby="none"')),
        SHEET + AS_A_SHEET,
        "",
        BY_NONE,
    ),
    "a dialog closed by none in a popover": (
        POPPED.format(DIALOG.format(' closedby="none"')),
        POP + AS_A_SHEET,
        "",
        BY_NONE,
    ),
    "a dialog that isn't modal in a modal dialog": (
        WITHIN.format("", DIALOG.format("")),
        SHEET + BESIDE,
        "",
        NOT_MODAL,
    ),
    "a dialog that isn't modal in a dialog closed by none": (
        WITHIN.format(' closedby="none"', DIALOG.format("")),
        SHEET + BESIDE,
        "",
        NOT_MODAL,
    ),
    "a dialog that isn't modal in a popover": (
        POPPED.format(DIALOG.format("")),
        POP + BESIDE,
        "",
        NOT_MODAL,
    ),
    "a dialog that refuses its cancel in a modal dialog": (
        WITHIN.format("", DIALOG.format(' oncancel="event.preventDefault()"')),
        SHEET + AS_A_SHEET,
        "",
        CANCELLED,
    ),
    "a modal dialog in a modal dialog": (
        WITHIN.format("", DIALOG.format("")),
        SHEET + AS_A_SHEET,
        "",
        "",
    ),
    "a modal dialog in a dialog closed by none": (
        WITHIN.format(' closedby="none"', DIALOG.format("")),
        SHEET + AS_A_SHEET,
        "",
        "",
    ),
    "a modal dialog in a dialog that isn't modal": (
        WITHIN.format("", DIALOG.format("")),
        'at("outer").show(); ' + AS_A_SHEET,
        "",
        "",
    ),
    "a dialog closed by any in a dialog closed by none": (
        WITHIN.format(' closedby="none"', DIALOG.format(' closedby="any"')),
        SHEET + BESIDE,
        "",
        "",
    ),
    "a dialog shown by its open attribute": (
        DIALOG.format(""),
        'at("keys").open = true;',
        "",
        NOT_MODAL,
    ),
    "a dialog closed by any, shown by its open attribute": (
        DIALOG.format(' closedby="any"'),
        'at("keys").setAttribute("open", "");',
        "",
        "",
    ),
    "a popover and a tip in a shadow root shown after it": (
        '<div id="keys" popover><h2>Keys</h2><div id="host"></div></div>',
        AS_A_CARD + IN_A_SHADOW.format(HOST, "<div popover><p>A tip</p></div>", "showPopover"),
        "",
        ANOTHER,
    ),
    "a modal dialog and a sheet in a shadow root shown after it": (
        DIALOG.format("") + '<div id="host"></div>',
        AS_A_SHEET + IN_A_SHADOW.format(HOST, "<dialog><p>Another sheet</p></dialog>", "showModal"),
        "",
        ANOTHER,
    ),
    "a modal dialog and a sheet two shadow roots down shown after it": (
        DIALOG.format("") + '<div id="host"></div>',
        AS_A_SHEET
        + DEEPER
        + IN_A_SHADOW.format(
            "outer.firstChild", "<dialog><p>Another sheet</p></dialog>", "showModal"
        ),
        "",
        ANOTHER,
    ),
    "a popover with a dialog up at rest beside it": (
        CARD.format("") + '<dialog id="tip" open><p>A note</p></dialog>',
        AS_A_CARD,
        "",
        "",
    ),
    "a modal dialog with a dialog shown at rest beside it": (
        DIALOG.format("") + '<dialog id="tip"><p>A note</p></dialog>',
        AS_A_SHEET,
        "",
        "",
    ),
    "a popover with a dialog shown at rest in a shadow root": (
        CARD.format("") + '<div id="host"></div>',
        AS_A_CARD,
        "",
        "",
    ),
    "a popover beside a popover never shown in a shadow root": (
        CARD.format("") + '<div id="host"></div>',
        f"{NEVER_SHOWN} {AS_A_CARD}",
        "",
        "",
    ),
    "a popover slotted in a component in a dialog closed by none": (
        WITHIN.format(' closedby="none"', f'<div id="host">{CARD.format("")}</div>'),
        f'at("host").attachShadow({{ mode: "open" }}).innerHTML = "<slot></slot>"; {IN_A_SHEET}',
        "",
        "",
    ),
    "a popover slotted in a component slotted into a sheet in a shadow root": (
        f'<div id="shell"><div id="host">{CARD.format("")}</div></div>',
        'at("host").attachShadow({ mode: "open" }).innerHTML = "<slot></slot>";'
        + IN_A_SHADOW.format('at("shell")', "<dialog><slot></slot></dialog>", "showModal")
        + f" {AS_A_CARD}",
        "",
        "",
    ),
    "a modal dialog with a modal dialog up at rest beside it": (
        DIALOG.format("") + '<dialog id="tip"><p>A note</p></dialog>',
        AS_A_SHEET,
        "",
        "",
    ),
    "a popover with a dialog closed by any shown at rest beside it": (
        CARD.format("") + '<dialog id="tip" closedby="any"><p>A note</p></dialog>',
        AS_A_CARD,
        "",
        "",
    ),
    "a list bare in a sheet at rest with a sheet at rest beside it": (
        WITHIN.format("", '<div id="keys" hidden><h2>Keys</h2></div>')
        + '<dialog id="tip"><p>A note</p></dialog>',
        'at("keys").hidden = false;',
        "",
        "",
    ),
    "a modal dialog and a sheet shown after it in a shadow root made in a frame": (
        DIALOG.format(""),
        AS_A_SHEET
        + IN_A_SHADOW.format(FRAMED, "<dialog><p>Another sheet</p></dialog>", "showModal"),
        "",
        ANOTHER,
    ),
    "a modal dialog whose form names a control parentNode": (
        f'<dialog id="keys"><form method="dialog"><h2>Keys</h2>{NAMED}</form></dialog>',
        AS_A_SHEET,
        "",
        "",
    ),
    "a popover whose form names a control parentNode and a tip shown after it": (
        f'<div id="keys" popover><form><h2>Keys</h2>{NAMED}</form>{TIP}</div>',
        AS_A_CARD + THEN_A_TIP,
        "",
        ANOTHER,
    ),
    "a popover whose form names two controls parentNode and a tip shown after it": (
        f'<div id="keys" popover><form><h2>Keys</h2>{NAMED}{NAMED}</form>{TIP}</div>',
        AS_A_CARD + THEN_A_TIP,
        "",
        ANOTHER,
    ),
    "a modal dialog whose form holds a tip that holds a control named parentNode": (
        (
            '<dialog id="keys"><form><h2>Keys</h2>'
            f'<div id="tip" popover><p>A tip</p>{NAMED}</div></form></dialog>'
        ),
        AS_A_SHEET + THEN_A_TIP,
        "",
        ANOTHER,
    ),
    "a popover whose form names two controls shadowRoot": (
        (
            '<div id="keys" popover><form><h2>Keys</h2>'
            '<input name="shadowRoot"><input name="shadowRoot"></form></div>'
        ),
        AS_A_CARD,
        "",
        "",
    ),
    "a form shown as a popover with a control named contains": (
        '<form id="keys" popover><h2>Keys</h2><input name="contains"></form>',
        AS_A_CARD,
        "",
        "",
    ),
    "a popover slotted into a sheet in a shadow root": (
        f'<div id="host">{CARD.format("")}</div>',
        IN_A_SHADOW.format(HOST, "<dialog><slot></slot></dialog>", "showModal") + " " + AS_A_CARD,
        "",
        "",
    ),
    "a modal dialog and a tip shown after it": (
        f'<dialog id="keys"><h2>Keys</h2>{TIP}</dialog>',
        AS_A_SHEET + THEN_A_TIP,
        "",
        ANOTHER,
    ),
    "a popover and a tip shown after it": (
        f'<div id="keys" popover><h2>Keys</h2>{TIP}</div>',
        AS_A_CARD + THEN_A_TIP,
        "",
        ANOTHER,
    ),
    "a modal dialog and a second shown after it": (
        DIALOG.format("") + '<dialog id="tip"><p>Another sheet</p></dialog>',
        AS_A_SHEET + ' at("tip").showModal();',
        "",
        ANOTHER,
    ),
}
# The rows whose list a real Escape closes while the sheet round it stays up and keeps
# focus, so the probe gets as far as asking for focus back and rightly says it isn't.
SHEET_STAYS = {
    "a popover in a dialog closed by none",
    "a modal dialog in a modal dialog",
    "a modal dialog in a dialog closed by none",
    "a modal dialog in a dialog that isn't modal",
    "a dialog closed by any in a dialog closed by none",
    "a popover slotted into a sheet in a shadow root",
    "a popover slotted in a component in a dialog closed by none",
    "a popover slotted in a component slotted into a sheet in a shadow root",
}
# Two sheets up as the page loads, the list to come up bare in the first: with no key between
# the two a browser closes both on one Escape, and the list goes with its sheet.
TWO_AT_REST = 'at("outer").showModal(); at("tip").showModal();'
# What a row's page does as it loads, before any key: a layer up at rest was shown before
# the list, so a real Escape asks the list first.
AT_REST = {
    "a modal dialog with a dialog shown at rest beside it": 'at("tip").show();',
    "a popover with a dialog shown at rest in a shadow root": IN_A_SHADOW.format(
        HOST, "<dialog><p>A note</p></dialog>", "show"
    ),
    "a modal dialog with a modal dialog up at rest beside it": 'at("tip").showModal();',
    "a popover with a dialog closed by any shown at rest beside it": 'at("tip").show();',
    "a list bare in a sheet at rest with a sheet at rest beside it": TWO_AT_REST,
}
# A row named here and not there would lose its layer at rest and pass as a plain list.
assert AT_REST.keys() <= LEFT.keys(), AT_REST.keys() - LEFT.keys()
# Whether the page's Keys list is up: its heading drawn, within whatever holds it.
UP = '(() => document.querySelector("#keys h2")?.checkVisibility() === true)()'


def shown_by(markup: str, show: str, on_escape: str, at_rest: str = "") -> str:
    """Give the script of a page whose ? shows `markup` by `show`, and no more."""
    return f"""
      const at = (id) => document.getElementById(id);
      document.body.innerHTML = `<header>{SKIP}</header><main id="main"><h1>A page</h1></main>
        {markup}`;
      {at_rest}
      document.addEventListener("keydown", (event) => {{
        if (event.key === "?") {{
          {show}
        }} else if (event.key === "Escape") {{
          {on_escape}
        }}
      }});
    """


def left(case: str) -> str:
    """Give the script of a page whose ? shows its Keys list as `case` says."""
    return shown_by(*LEFT[case][:3], AT_REST.get(case, ""))


def stays(answer: list[str]) -> str | None:
    """Give what the probe says keeps the list up, "" where it gives no reason, if it stays."""
    line = next((line for line in answer if line.startswith(SHORT[0])), None)
    if line is None:
        return None
    return line.removeprefix(SHORT[0]).removeprefix(OVER).removeprefix(": ")


def lost(answer: list[str]) -> str | None:
    """Give the line of the probe's answer that says focus didn't come back, if it says so."""
    return next((line for line in answer if line.startswith(LOST)), None)


def kept(answer: list[str]) -> bool:
    """Say whether the probe asked for focus back after Escape and found it back."""
    short = [line for line in answer if line.startswith(SHORT)]
    assert not short, f"the probe never asked for focus back: {short}"
    return lost(answer) is None


def test_a_list_closed_in_place_keeps_focus(tab: Page) -> None:
    answer = closed_in_place(tab, SKIP, "")
    assert kept(answer), f"a list closed in place lost focus: {answer}"


@pytest.mark.parametrize("case", list(LEFT))
def test_a_list_left_to_the_browser_is_said_to_stay_where_a_real_escape_leaves_it(
    tab: Page, case: str
) -> None:
    drawn(tab, left(case))
    tab.keyboard.press("?")
    assert tab.evaluate(UP), f"{case} never showed on a real ?"
    tab.keyboard.press("Escape")
    left_up = bool(tab.evaluate(UP))
    answer = probe(tab, left(case))
    assert SHORT[1] not in answer, f"the probe's ? never showed {case}: {answer}"
    why = stays(answer)
    if left_up:
        named = LEFT[case][3]
        assert named, f"a real Escape left {case} up, and this table names no reason"
        assert why is not None, f"a real Escape left {case} up, and the probe passed it: {answer}"
        assert why.startswith(named), f"{case} is kept up by something else: {why}"
    else:
        assert not LEFT[case][3], f"a real Escape closed {case}, and this table names a reason"
        assert why is None, f"a real Escape closed {case}, and the probe: {answer}"
        back = case not in SHEET_STAYS
        assert kept(answer) == back, (
            f"{case} closes with focus back: {back}, and the probe: {answer}"
        )


def test_a_list_left_up_is_said_to_be_over_the_page_still(tab: Page) -> None:
    """A list the probe opened and couldn't close misleads whatever is run on the page next."""
    answer = probe(tab, left("a manual popover"))
    assert [line for line in answer if line.startswith(SHORT[0] + OVER)], answer


def test_a_plain_list_whose_page_refuses_escape_is_given_no_reason(tab: Page) -> None:
    """No browser closes a list that is neither a popover nor a dialog, so none is blamed."""
    show = 'at("main").insertAdjacentHTML("beforeend", "<h2>Keys</h2>");'
    assert stays(probe(tab, shown_by("", show, REFUSED))) == ""


def test_a_browser_that_cant_be_asked_as_escape_asks_is_named(tab: Page) -> None:
    """Without requestClose the probe can't do a browser's part, and blames no page for it."""
    old = "delete HTMLDialogElement.prototype.requestClose;"
    why = stays(probe(tab, old + shown_by(DIALOG.format(""), AS_A_SHEET, "")))
    assert why is not None, "a dialog the probe can't ask to close passed"
    assert why.startswith("this browser can't ask a dialog to close"), why


def test_a_browser_that_doesnt_say_how_a_dialog_closes_is_read_by_whether_its_modal(
    tab: Page,
) -> None:
    """Without closedBy a dialog is asked only where every browser closes one: shown modal."""
    old = "delete HTMLDialogElement.prototype.closedBy;"
    why = stays(probe(tab, old + left("a dialog that isn't modal")))
    assert why is not None, "a dialog never shown modal passed where closedBy isn't said"
    assert why.startswith(NOT_MODAL), why
    assert stays(probe(tab, old + left("a modal dialog"))) is None


# A browser from before popovers: whatever reads a selector refuses one that names them.
NO_POPOVERS = """
  for (const kind of [Document, DocumentFragment, Element]) {
    for (const name of ["querySelectorAll", "querySelector", "closest", "matches"]) {
      const read = kind.prototype[name];
      if (read !== undefined) {
        kind.prototype[name] = function (selector) {
          if (selector.includes(":popover-open")) {
            throw new SyntaxError(selector);
          }
          return read.call(this, selector);
        };
      }
    }
  }
"""


def test_a_browser_that_cant_read_the_layers_still_gets_the_words_for_ears(tab: Page) -> None:
    """seen.js reads the layers at rest as it runs, and seven probes ask it only for words."""
    drawn(tab, NO_POPOVERS)
    tab.evaluate((Path(os.environ["WEB_SKILL"]) / "seen.js").read_text())
    assert tab.evaluate("typeof globalThis.webSkill?.forEarsOnly") == "function"


def test_a_browser_that_cant_read_the_layers_is_told_its_list_stays(tab: Page) -> None:
    """The probe has shown the list by then, so it says the list is up and why it can't tell."""
    why = stays(probe(tab, NO_POPOVERS + left("a modal dialog")))
    assert why is not None, "a list the probe couldn't read the layers round passed"
    assert why.startswith("what is up can't be read here"), why


def test_a_page_with_a_class_of_its_own_named_node_has_its_shadow_roots_read(tab: Page) -> None:
    """A page's script may name a class Node, which hides the browser's from what runs after."""
    case = "a modal dialog and a sheet in a shadow root shown after it"
    why = stays(probe(tab, "class Node {}\n" + left(case)))
    assert why is not None, "a sheet shown after the list in a shadow root went unseen"
    assert why.startswith(ANOTHER), why


def test_the_probe_run_before_what_it_shares_says_so_and_opens_nothing(tab: Page) -> None:
    """Without seen.js it has no Escape to press, so it opens no list it couldn't close."""
    drawn(tab, left("a popover"))
    alone = (Path(os.environ["WEB_SKILL"]) / "gate.js").read_text()
    answer = list(tab.evaluate(alone))
    assert len(answer) == 1, answer
    assert answer[0].startswith("this probe run after seen.js"), answer
    assert not tab.evaluate(UP), "it opened the list"


def test_a_page_that_tells_the_ask_by_its_old_number_is_shown_its_list(tab: Page) -> None:
    """A page's script may still tell ? by its old number, as it may Escape."""
    by_number = left("a popover").replace('event.key === "?"', "event.keyCode === 191")
    assert "keyCode === 191" in by_number, "the page still tells ? by its name"
    drawn(tab, by_number)
    tab.keyboard.press("?")
    assert tab.evaluate(UP), "a real ? doesn't carry its old number"
    answer = probe(tab, by_number)
    assert SHORT[1] not in answer, f"the probe's ? carried no old number: {answer}"


def test_a_list_closed_in_place_that_hands_focus_to_a_twin_fails(tab: Page) -> None:
    twin = '<a href="#main">Skip to the page</a>'
    after = 'document.querySelectorAll("a")[1].focus();'
    answer = closed_in_place(tab, twin + twin, after)
    assert not kept(answer), f"focus on a twin of a control still on the page passed: {answer}"
    named = f'{LOST}: it\'s on <a> "Skip to the page", alike but not the control it left'
    assert lost(answer) == named, f"it didn't say the twin isn't the control: {answer}"


def test_a_page_drawn_again_that_hands_focus_back_passes(tab: Page) -> None:
    after = 'document.querySelector("a.skip").focus();'
    answer = escaped(tab, SKIP, after)
    assert kept(answer), f"the skip link handed back was counted lost: {answer}"


def test_a_page_drawn_again_that_hands_focus_back_a_frame_later_passes(tab: Page) -> None:
    after = 'requestAnimationFrame(() => document.querySelector("a.skip").focus());'
    answer = escaped(tab, SKIP, after)
    assert kept(answer), f"a frame-later handback was counted lost: {answer}"


def test_a_page_drawn_again_that_leaves_focus_on_the_body_says_so(tab: Page) -> None:
    answer = escaped(tab, SKIP, "")
    assert not kept(answer), f"focus left on the body passed: {answer}"
    assert lost(answer) == f"{LOST}: it's on the body", f"it named somewhere else: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_another_link_names_it(tab: Page) -> None:
    head = f'{SKIP}<a href="/elsewhere/">Elsewhere</a>'
    after = 'document.querySelector("a[href=\\"/elsewhere/\\"]").focus();'
    answer = escaped(tab, head, after)
    assert not kept(answer), f"focus on another link passed: {answer}"
    named = f'{LOST}: it\'s on <a> "Elsewhere", unlike the control it left in its link and words'
    assert lost(answer) == named, f"it named another control: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_another_icon_button_names_its_label(
    tab: Page,
) -> None:
    after = 'document.querySelector("button[aria-label=Search]").focus();'
    answer = escaped(tab, MENU + SEARCH, after)
    assert not kept(answer), f"focus on another icon button passed: {answer}"
    named = f'{LOST}: it\'s on <button> "Search", unlike the control it left in its label'
    assert lost(answer) == named, f"it named another control: {answer}"


def test_a_page_drawn_again_after_its_list_hid_the_head_passes(tab: Page) -> None:
    # The control is read before ? is pressed, while no aria-hidden hides its words.
    answer = probe(
        tab,
        f"""
          const draw = () => {{
            document.body.innerHTML = `<header>{SKIP}</header><main><h1>A page</h1></main>`;
          }};
          draw();
          document.addEventListener("keydown", (event) => {{
            if (event.key === "?") {{
              document.querySelector("header").setAttribute("aria-hidden", "true");
              document.querySelector("main").insertAdjacentHTML("beforeend", "<h2>Keys</h2>");
            }} else if (event.key === "Escape") {{
              draw();
              document.querySelector("a.skip").focus();
            }}
          }});
        """,
    )
    assert kept(answer), f"the skip link handed back past a hidden head was counted lost: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_the_same_icon_button_passes(tab: Page) -> None:
    after = 'document.querySelector("button[aria-label=Menu]").focus();'
    answer = escaped(tab, MENU + SEARCH, after)
    assert kept(answer), f"the same icon button handed back was counted lost: {answer}"


def test_a_page_drawn_again_names_where_focus_went_in_at_most_40_characters(
    tab: Page,
) -> None:
    words = "Read the whole of the long account of what it does"
    head = f'{SKIP}<a href="/long/">{words}</a>'
    after = 'document.querySelector("a[href=\\"/long/\\"]").focus();'
    answer = escaped(tab, head, after)
    apart = "unlike the control it left in its link and words"
    named = f'{LOST}: it\'s on <a> "{words[:40]}", {apart}'
    assert lost(answer) == named, f"it didn't cut the words at 40 characters: {answer}"


# Two controls alike in all but one of the fields a redrawn control is
# matched by, where the probe says focus is when it's handed to the second,
# and the field it names as setting that apart: after a redraw, that isn't
# the first back. Handed to the first, it is.
ICON = '<svg viewBox="0 0 16 16"></svg>'
APART = {
    "tag": ('<button>Go</button><span tabindex="0">Go</span>', '<span> "Go"', "tag"),
    "id": ('<button id="one">Go</button><button id="two">Go</button>', '<button> "Go"', "id"),
    "link": ('<a href="/one/">Go</a><a href="/two/">Go</a>', '<a> "Go"', "link"),
    "form name": (
        '<button name="one">Go</button><button name="two">Go</button>',
        '<button> "Go"',
        "form name",
    ),
    "input's type": (
        '<input type="text" aria-label="Find"><input type="search" aria-label="Find">',
        '<input> "Find"',
        "type",
    ),
    "input's value": (
        '<input type="submit" value="Menu"><input type="submit" value="Search">',
        '<input> "Search"',
        "value and label",
    ),
    "words": ("<button>One</button><button>Two</button>", '<button> "Two"', "words"),
    "title": (
        f'<button title="Menu">{ICON}</button><button title="Search">{ICON}</button>',
        '<button> "Search"',
        "label",
    ),
    "image's alt": (
        (
            '<button><img alt="Menu" src="/menu.svg"></button>'
            '<button><img alt="Search" src="/search.svg"></button>'
        ),
        '<button> "Search"',
        "label",
    ),
    "image's alt over a shared title": (
        (
            '<button title="Menu"><img alt="Open" src="/open.svg"></button>'
            '<button title="Menu"><img alt="Close" src="/close.svg"></button>'
        ),
        '<button> "Close"',
        "label",
    ),
    "image input's alt": (
        (
            '<input type="image" alt="Menu" src="/menu.svg">'
            '<input type="image" alt="Search" src="/search.svg">'
        ),
        '<input> "Search"',
        "label",
    ),
    "form label": (
        "<label>Email <input></label><label>Password <input></label>",
        '<input> "Password"',
        "label",
    ),
    "labelling element": (
        (
            '<i id="menu" hidden>Menu</i><i id="search" hidden>Search</i>'
            f'<button aria-labelledby="menu">{ICON}</button>'
            f'<button aria-labelledby="search">{ICON}</button>'
        ),
        '<button> "Search"',
        "label",
    ),
    "labelling element hidden from readers": (
        (
            '<i id="menu" aria-hidden="true">Menu</i>'
            '<i id="search" aria-hidden="true">Search</i>'
            f'<button aria-labelledby="menu">{ICON}</button>'
            f'<button aria-labelledby="search">{ICON}</button>'
        ),
        '<button> "Search"',
        "label",
    ),
    "labelling element by its own label": (
        (
            '<i id="menu" aria-label="Menu"></i><i id="search" aria-label="Search"></i>'
            f'<button aria-labelledby="menu">{ICON}</button>'
            f'<button aria-labelledby="search">{ICON}</button>'
        ),
        '<button> "Search"',
        "label",
    ),
    "labelling element by its image": (
        (
            '<span id="menu" hidden><img alt="Menu" src="/menu.svg"></span>'
            '<span id="search" hidden><img alt="Search" src="/search.svg"></span>'
            f'<button aria-labelledby="menu">{ICON}</button>'
            f'<button aria-labelledby="search">{ICON}</button>'
        ),
        '<button> "Search"',
        "label",
    ),
    "labelling element over a shared aria-label": (
        (
            '<i id="open" hidden>Open</i><i id="close" hidden>Close</i>'
            f'<button aria-label="Menu" aria-labelledby="open">{ICON}</button>'
            f'<button aria-label="Menu" aria-labelledby="close">{ICON}</button>'
        ),
        '<button> "Close"',
        "label",
    ),
    "labelling ids apart by any HTML space": (
        (
            '<i id="open" hidden>Open</i><i id="menu" hidden>Menu</i>'
            '<i id="search" hidden>Search</i>'
            f'<button aria-labelledby="open&#10;menu">{ICON}</button>'
            f'<button aria-labelledby="open&#9;&#12;&#13;search">{ICON}</button>'
        ),
        '<button> "Open Search"',
        "label",
    ),
}
CONTROLS = 'document.querySelectorAll("header :is(a, button, input, [tabindex])")'


@pytest.mark.parametrize("case", list(APART))
def test_a_page_drawn_again_that_hands_focus_to_a_control_apart_by_one_field_fails(
    tab: Page, case: str
) -> None:
    head, where, field = APART[case]
    answer = escaped(tab, head, f"{CONTROLS}[1].focus();")
    assert not kept(answer), f"a control apart only by its {case} passed: {answer}"
    # Named as the second control, set apart from the first by that field alone.
    named = f"{LOST}: it's on {where}, unlike the control it left in its {field}"
    assert lost(answer) == named, f"it named another place or field: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_a_control_apart_in_three_fields_names_each(
    tab: Page,
) -> None:
    answer = escaped(tab, '<button>One</button><a href="/two/">Two</a>', f"{CONTROLS}[1].focus();")
    named = f'{LOST}: it\'s on <a> "Two", unlike the control it left in its tag, link and words'
    assert lost(answer) == named, f"it didn't list every field apart: {answer}"


@pytest.mark.parametrize("case", list(APART))
def test_a_page_drawn_again_that_hands_focus_back_to_a_control_told_by_one_field_passes(
    tab: Page, case: str
) -> None:
    head, _, _ = APART[case]
    answer = escaped(tab, head, f"{CONTROLS}[0].focus();")
    assert kept(answer), f"a control told by its {case}, handed back, was counted lost: {answer}"


# A control first drawn from markup laid out over lines, and drawn again on
# Escape from markup that isn't: a reader hears the same words.
SPREAD = {
    "labelling element": (
        f'<i id="l" hidden>\n  Open\n  menu\n</i><button aria-labelledby="l">{ICON}</button>',
        f'<i id="l" hidden>Open menu</i><button aria-labelledby="l">{ICON}</button>',
    ),
    "labelling element by its image": (
        (
            '<span id="l" hidden>\n  <img alt="Open menu" src="/menu.svg">\n</span>'
            f'<button aria-labelledby="l">{ICON}</button>'
        ),
        (
            '<span id="l" hidden><img alt="Open menu" src="/menu.svg"></span>'
            f'<button aria-labelledby="l">{ICON}</button>'
        ),
    ),
    "words": ("<button>\n  Open\n  menu\n</button>", "<button>Open menu</button>"),
}


@pytest.mark.parametrize("case", list(SPREAD))
def test_a_page_drawn_again_from_markup_spaced_otherwise_that_hands_focus_back_passes(
    tab: Page, case: str
) -> None:
    head, again = SPREAD[case]
    answer = escaped(tab, head, f"{CONTROLS}[0].focus();", again)
    assert kept(answer), f"its {case} spaced otherwise was counted lost: {answer}"
