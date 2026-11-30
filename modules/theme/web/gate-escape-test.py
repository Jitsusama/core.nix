"""The web-design skill's first probe (skill/gate.js), held to focus coming back after Escape.

The probe asks for the Keys list with ? from the page's first control, closes
it with Escape and asks that focus be back on that control. A page that draws
itself again on Escape, as The Well does, hands focus back to the same control
as a new element, so the probe counts a control drawn again with the same
tag, id, link, form name, label and words as the same one, a frame or two
later too. Each case opens a small page whose Escape keeps its control, draws
it again or loses it, runs the probe on it as a live page's test does, and
reads only whether its answer says focus didn't come back. The probe's path
comes from WEB_SKILL, as the check running this sets it, and its browser and
tab from probe_browser.py, loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = (Path(os.environ["WEB_SKILL"]) / "gate.js").read_text()
ORIGIN = "http://gate.test/"
# What the probe says while focus isn't back after Escape.
LOST = "focus didn't come back after Escape"
SKIP = '<a class="skip" href="#main">Skip to the page</a>'
MENU = '<button aria-label="Menu"><svg viewBox="0 0 16 16"></svg></button>'
SEARCH = '<button aria-label="Search"><svg viewBox="0 0 16 16"></svg></button>'


def escaped(tab: Page, head: str, after: str) -> list[str]:
    """Probe a page whose head holds `head`, and whose Escape draws it all again and runs `after`.

    ? adds the Keys list to the page. Escape draws the whole page again,
    taking that list and every control with it, then runs `after`, the
    script that hands focus to a control of the new page, or doesn't.
    """
    script = f"""
      const draw = () => {{
        document.body.innerHTML = `<header>{head}</header><main id="main"><h1>A page</h1></main>`;
      }};
      draw();
      document.addEventListener("keydown", (event) => {{
        if (event.key === "?") {{
          document.querySelector("main").insertAdjacentHTML("beforeend", "<h2>Keys</h2>");
        }} else if (event.key === "Escape") {{
          draw();
          {after}
        }}
      }});
    """
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title></head>'
        f"<body><script>{script}</script>"
    )
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    return list(tab.evaluate(PROBE))


def lost(answer: list[str]) -> bool:
    """Say whether the probe's answer says focus didn't come back."""
    return any(line.startswith(LOST) for line in answer)


def test_a_list_closed_in_place_keeps_focus(tab: Page) -> None:
    page = (
        '<!doctype html><html lang="en-CA"><head><title>A page</title></head><body>'
        f'<header>{SKIP}</header><main id="main"><h1>A page</h1></main><script>'
        'document.addEventListener("keydown", (event) => {'
        ' if (event.key === "?") document.querySelector("main")'
        '.insertAdjacentHTML("beforeend", "<h2>Keys</h2>");'
        ' else if (event.key === "Escape") document.querySelector("h2").remove(); });'
        "</script>"
    )
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    answer = list(tab.evaluate(PROBE))
    assert not lost(answer), f"a list closed in place lost focus: {answer}"


def test_a_page_drawn_again_that_hands_focus_back_passes(tab: Page) -> None:
    after = 'document.querySelector("a.skip").focus();'
    answer = escaped(tab, SKIP, after)
    assert not lost(answer), f"the skip link handed back was counted lost: {answer}"


def test_a_page_drawn_again_that_hands_focus_back_a_frame_later_passes(tab: Page) -> None:
    after = 'requestAnimationFrame(() => document.querySelector("a.skip").focus());'
    answer = escaped(tab, SKIP, after)
    assert not lost(answer), f"a frame-later handback was counted lost: {answer}"


def test_a_page_drawn_again_that_leaves_focus_on_the_body_fails(tab: Page) -> None:
    answer = escaped(tab, SKIP, "")
    assert lost(answer), f"focus left on the body passed: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_another_link_fails(tab: Page) -> None:
    head = f'{SKIP}<a href="/elsewhere/">Elsewhere</a>'
    after = 'document.querySelector("a[href=\\"/elsewhere/\\"]").focus();'
    answer = escaped(tab, head, after)
    assert lost(answer), f"focus on another link passed: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_another_icon_button_fails(tab: Page) -> None:
    after = 'document.querySelector("button[aria-label=Search]").focus();'
    answer = escaped(tab, MENU + SEARCH, after)
    assert lost(answer), f"focus on another icon button passed: {answer}"


def test_a_page_drawn_again_that_hands_focus_to_the_same_icon_button_passes(tab: Page) -> None:
    after = 'document.querySelector("button[aria-label=Menu]").focus();'
    answer = escaped(tab, MENU + SEARCH, after)
    assert not lost(answer), f"the same icon button handed back was counted lost: {answer}"
