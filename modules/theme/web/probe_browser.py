"""The headless Chromium every test of the web-design skill's probes reads its pages in.

Each probe's test (gate-test.py, homes-test.py, looks-test.py and the rest)
loads this as a pytest plugin (`-p probe_browser`), with this folder on
Python's path as its check sets it, and takes the `browser` fixture it
gives, so the browser is opened one way, once per test file, and the `tab`
fixture, a fresh tab at a desk's width for each case. A test reading its
pages at another width gives a `tab` of its own, as pixels-test.py does at a
phone's, or sets this one's size, as orphans-test.py does. A probe measured
against the window (first.js, rest.js) takes `desk` or `phone`, that tab at the
two sizes the gate runs at, and `answered`, which serves a whole page and gives
what the probe says of it, so the two tests open their pages one way. A test
reads a probe's text through `text_of`, which puts what the probes share
(seen.js) before it, as whatever runs a probe in a page must.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from playwright.sync_api import Browser, sync_playwright

if TYPE_CHECKING:
    from collections.abc import Iterator

    from playwright.sync_api import Page, ViewportSize

# The two windows the gate runs its probes at (checks.md).
DESK: ViewportSize = {"width": 1440, "height": 900}
PHONE: ViewportSize = {"width": 390, "height": 844}
# Where `answered` serves its page, by the tab's own route, so no network is asked.
ORIGIN = "http://probe.test/"


def text_of(name: str) -> str:
    """Give the skill's probe `name` as one text to run in a page, seen.js before it."""
    skill = Path(os.environ["WEB_SKILL"])
    return ";\n".join((skill / part).read_text() for part in ("seen.js", name))


@pytest.fixture(scope="module")
def browser() -> Iterator[Browser]:
    """One headless Chromium for every case."""
    with sync_playwright() as playwright:
        # The build sandbox's /dev/shm is small, and a tab that outgrows it
        # crashes mid-load, so the browser keeps that memory in a temporary
        # file instead, as the live pages' tests do (live_page.py).
        opened = playwright.chromium.launch(args=["--disable-dev-shm-usage"])
        yield opened
        opened.close()


@pytest.fixture
def tab(browser: Browser) -> Iterator[Page]:
    """Open a fresh tab at a desk's width."""
    opened = browser.new_page(viewport={"width": 1024, "height": 640})
    yield opened
    opened.close()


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


def answered(tab: Page, probe: str, style: str, body: str, kind: str) -> list[str]:
    """Open `body` as a page of `kind` under `style`, and give what `probe` answers.

    The page comes by a real navigation, as a live page does, so the probe
    reads it as published.
    """
    page = (
        f'<!doctype html><html lang="en-CA"{kind}><head><title>A page</title>'
        f"<style>{style}</style></head><body>{body}</body></html>"
    )
    sent = "text/html; charset=utf-8"
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)
    found = tab.evaluate(probe)
    if not isinstance(found, list):
        said = f"the probe answered {found!r}, not a list of lines"
        raise TypeError(said)
    return [str(line) for line in found]
