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
come back, where it says focus is and what sets that apart. Three more
show the list as a popover the page never puts away itself, since the
browser answers a real Escape for one and the probe's made-up key reaches
no browser: one the browser would put away passes, and one whose page
refuses the key, or that no Escape puts away, is said to stay. The probe's
path comes from WEB_SKILL, as the check running this sets it, and its
browser and tab from probe_browser.py, loaded as a plugin.
"""

import json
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
SKIP = '<a class="skip" href="#main">Skip to the page</a>'
MENU = '<button aria-label="Menu"><svg viewBox="0 0 16 16"></svg></button>'
SEARCH = '<button aria-label="Search"><svg viewBox="0 0 16 16"></svg></button>'


def probe(tab: Page, script: str) -> list[str]:
    """Run the probe on a page drawn by `script`, every other request answered 404."""
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title></head>'
        f"<body><script>{script}</script>"
    )
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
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


def carded(tab: Page, kind: str, on_escape: str = "") -> list[str]:
    """Probe a page whose ? shows its Keys list as a popover of `kind`, and never puts it away.

    Its Escape runs `on_escape` and nothing else. A browser puts an `auto` popover away on a
    real Escape once the page has heard the key and not refused it, and a `manual` one never.
    """
    return probe(
        tab,
        f"""
          document.body.innerHTML = `<header>{SKIP}</header><main id="main"><h1>A page</h1></main>
            <div id="keys" popover="{kind}"><h2>Keys</h2></div>`;
          document.addEventListener("keydown", (event) => {{
            if (event.key === "?") {{
              document.getElementById("keys").showPopover();
            }} else if (event.key === "Escape") {{
              {on_escape}
            }}
          }});
        """,
    )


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


def test_a_card_the_browser_would_put_away_keeps_focus(tab: Page) -> None:
    answer = carded(tab, "auto")
    assert kept(answer), f"a popover the browser puts away on Escape lost focus: {answer}"


def test_a_card_whose_page_refuses_escape_is_said_to_stay(tab: Page) -> None:
    answer = carded(tab, "auto", "event.preventDefault();")
    assert SHORT[0] in answer, f"a popover kept up by its page's own Escape passed: {answer}"


def test_a_card_no_escape_puts_away_is_said_to_stay(tab: Page) -> None:
    answer = carded(tab, "manual")
    assert SHORT[0] in answer, f"a popover the browser leaves up on Escape passed: {answer}"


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
