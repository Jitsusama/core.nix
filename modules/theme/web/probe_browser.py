"""The headless Chromium every test of the web-design skill's probes reads its pages in.

Each probe's test (gate-test.py, homes-test.py, looks-test.py and the rest)
loads this as a pytest plugin (`-p probe_browser`), with this folder on
Python's path as its check sets it, and takes the `browser` fixture it
gives, so the browser is opened one way, once per test file, and the `tab`
fixture, a fresh tab at a desk's width for each case. A test reading its
pages at another width gives a `tab` of its own, as pixels-test.py does at a
phone's, or sets this one's size, as orphans-test.py does.
"""

from typing import TYPE_CHECKING

import pytest
from playwright.sync_api import Browser, sync_playwright

if TYPE_CHECKING:
    from collections.abc import Iterator

    from playwright.sync_api import Page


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
