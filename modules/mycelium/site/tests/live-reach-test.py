"""Whether the map this machine serves reaches every cell of its realm.

The live page at MAP_CHECK_ROOT, opened with `?reach`, says each time it
draws the node's reading which cells it misses and why (reach.ts):
unreachable (a cell with no mark, or no name), unnamed (a session named
only by where it runs), apart from its maker, or alone though it talks.
The map draws nothing until the node has said who talks with whom, so an
answer comes only once its web is laid out. The answer says which layout
judged it, and one that isn't the layout by talk is a check that broke,
not a map that misses nothing: a page served from before the map was laid
out so judged other things.
What it said is written to MAP_CHECK_SAID, for mycelium-map-check
(map-check.sh) to print; nothing is written when the map never read the
node.
"""

import json
import os
import re
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from playwright.sync_api import Browser, ViewportSize, expect, sync_playwright

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = os.environ["MAP_CHECK_ROOT"]
SAID = Path(os.environ["MAP_CHECK_SAID"])
# How long the map may take to hear the node and draw its whole realm.
LIVE_MS = 60_000
SIZE: ViewportSize = {"width": 1440, "height": 900}


@pytest.fixture
def browser() -> Iterator[Browser]:
    """Headless Chromium in its own sandbox, since it draws what the realm's peers wrote."""
    with sync_playwright() as playwright:
        launched = playwright.chromium.launch(
            chromium_sandbox=True, args=["--host-resolver-rules=MAP sites.localhost 127.0.0.1"]
        )
        yield launched
        launched.close()


def test_the_map_on_this_machine_reaches_every_cell(browser: Browser) -> None:
    context = browser.new_context(viewport=SIZE)
    page = context.new_page()
    page.goto(f"{ROOT}mycelium/?reach")
    expect(page.locator("#asof"), "the map never read the node").to_have_attribute(
        "data-state", "live", timeout=LIVE_MS
    )
    html = page.locator("html")
    expect(html, "the map never said its reach").to_have_attribute(
        "data-reach", re.compile("."), timeout=LIVE_MS
    )
    said = json.loads(html.get_attribute("data-reach") or "{}")
    context.close()
    # Written before it is judged, so the command that runs this reads which
    # layout answered and says so, where an empty file says only "broke".
    SAID.write_text(json.dumps(said))
    assert said.get("by") == "talk", f"the map answered for its layout by {said.get('by')}"
    assert said["failures"] == [], f"the map misses {said['count']} cells"
