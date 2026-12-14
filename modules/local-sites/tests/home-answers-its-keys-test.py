"""The home of the local sites, as its builder writes it, answers its keys in a browser.

The home is the one home.py builds from a record of three sites and the theme's
web kit, served by the real local-sites server with the kit's scripts and the
web kit mounted where every site reads them, so a theme or font it can't reach
there is logged. In headless Chromium j and k, and the arrows, step its cursor
from site to site and hold it at the ends, g twice (and not once) and G go to
the first and the last, Return opens the site the cursor is on and coming back
up from it finds the cursor on it, ? and F1 open
its list of keys and Escape closes it, its head shows one "?" and no key or
switch, a key tapped in the list that "?" opens closes it and steps, the kit's
script opens the list where the browser has no command for it,
the arrows on the theme switch choose a look and leave the cursor where it was,
and the look chosen holds on the next visit. Its mark is drawn in each look's
own tint from the kit. It passes the web-design skill's page checks at a
phone's width and a desk's in both looks, which wait for a face still on its
way before they measure, and anything it logs fails it. A
document whose head is a hero rather than a head answers a tap on its shown
keys too. With scripts off it still stands, its title in a face the kit
brought. The server, the browser and the tab are
modules/local-sites/tests/live_page.py's.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from live_page import LOOKS, SIZES, Opened, serving
from playwright.sync_api import Browser, Page, expect

if TYPE_CHECKING:
    from collections.abc import Iterator

    from playwright.sync_api import Route

# Three sites, one in each of the home's beds and in the order they show, as a
# session records them; each is a page of its own the cursor can open.
SITES = [
    {"path": "tern/", "name": "Tern", "what": "Why it's so.", "kind": "explainer"},
    {"path": "kestrel/", "name": "Kestrel", "what": "A first look.", "kind": "mock"},
    {"path": "osprey/", "name": "Osprey", "what": "How it went.", "kind": "record"},
]
NAMES = [site["name"] for site in SITES]
# A document on the kit's script whose header is a hero, as one-kit's is.
DOCUMENT = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Heron</title>
<link rel="icon" href="data:,">
<link rel="stylesheet" href="../kit/theme.css">
<link rel="stylesheet" href="../kit/base.css">
<link rel="stylesheet" href="/local-sites/kit/switch.css">
<script type="module" src="/local-sites/kit/document.js"></script>
</head>
<body>
<header class="hero"><p class="keys"><kbd>j</kbd> and <kbd>k</kbd> step</p></header>
<main>
<section class="part"><h2>First</h2></section>
<section class="part"><h2>Second</h2></section>
</main>
</body>
</html>
"""
# Each face the page asked for once all are settled, as its family and how it
# ended, but for the stand-ins, which name a face of the machine's own.
FACES_SAID = """() => document.fonts.ready.then(() => [...document.fonts]
  .filter((face) => !face.family.includes("Stand-in"))
  .map((face) => `${face.family}:${face.status}`))"""
# The name of the site whose link says it's the cursor.
CURSOR = '.sites a[aria-current="true"] .name'
# Longer than the kit's 600 ms for a second g to count as the pair.
PAST_TWICE_MS = 1000
# Where the kit's theme.css starts its light look, and the mark its dark one.
LIGHT = "@media (prefers-color-scheme: light)"
DARK_STROKE = re.compile(r"dark\) \{ g \{ stroke: ([^;]+); \}")
LIGHT_STROKE = re.compile(r"^    g \{ stroke: ([^;]+); \}", re.MULTILINE)
# A face asked for once the page has loaded, under an address of its own that a test can
# hold: the page's own are fetched ahead of its load, which waits for them.
LATE_FACE = """() => {
  const late = new FontFace("Late", "url(/late.woff2)");
  document.fonts.add(late);
  void late.load();
}"""
# Long enough for the checks to have measured, and well short of the page's own cap.
SOON_MS = 500


@pytest.fixture
def home(tmp_path: Path) -> Iterator[str]:
    """Serve the home as home.py builds it among the documents, giving its address."""
    with serving(tmp_path, {}, {}) as (address, _):
        documents = tmp_path / "documents"
        # The documents keep a kit of their own, as a document must stand
        # alone; the home reads none of it, but the copy the sites share.
        shutil.copytree(os.environ["WEB_KIT"], documents / "kit")
        record = {"about": "a stand-in", "sites": SITES}
        (documents / "sites.json").write_text(json.dumps(record))
        for site in SITES:
            (documents / site["path"]).mkdir()
            (documents / site["path"] / "index.html").write_text(
                f"<!doctype html>\n<title>{site['name']}</title>\n"
            )
        (documents / "heron").mkdir()
        (documents / "heron" / "index.html").write_text(DOCUMENT)
        sources = Path(os.environ["HOME_SOURCES"])
        theme = Path(os.environ["WEB_KIT"]) / "theme.css"
        subprocess.run([sys.executable, sources / "home.py", sources, documents, theme], check=True)
        yield address


@pytest.fixture
def tab(browser: Browser, home: str) -> Iterator[Page]:
    """Open a desk-sized tab on the home in the dark look, failing if the page logs."""
    opened = Opened(browser, home, SIZES[-1], "dark")
    yield opened.page
    opened.close()


def pressing(page: Page, keys: str, then: str) -> None:
    """Press each of `keys` in turn, after which the cursor is on the site named `then`."""
    for key in keys.split():
        page.keyboard.press(key)
    expect(page.locator(CURSOR), f"{keys} left the cursor elsewhere").to_have_text(then)


def test_the_home_steps_from_site_to_site_and_holds_at_the_ends(tab: Page) -> None:
    """j, k and the arrows step the cursor; neither end is passed."""
    expect(tab.locator(CURSOR), "the cursor didn't start on the first").to_have_text(NAMES[0])
    pressing(tab, "j", NAMES[1])
    pressing(tab, "j j", NAMES[2])
    pressing(tab, "k", NAMES[1])
    pressing(tab, "ArrowDown", NAMES[2])
    pressing(tab, "ArrowUp k k", NAMES[0])


def test_g_twice_and_capital_g_go_to_the_first_and_the_last(tab: Page) -> None:
    """G goes to the last site, and g pressed twice back to the first."""
    pressing(tab, "G", NAMES[-1])
    tab.keyboard.press("g")
    # Past the pair's window, so a lone g has had its chance to move the cursor.
    tab.wait_for_timeout(PAST_TWICE_MS)
    expect(tab.locator(CURSOR), "a single g moved the cursor").to_have_text(NAMES[-1])
    pressing(tab, "g g", NAMES[0])


def test_the_head_shows_one_question_mark_and_no_keys_or_switch(tab: Page) -> None:
    """The head names no key and holds no switch: its "?" is all it shows of either."""
    head = tab.locator(".page-head")
    expect(head.locator("kbd"), "the head still names a key").to_have_count(0)
    expect(head.locator(".switch"), "the head still holds the switch").to_have_count(0)
    expect(head.locator("button.help"), 'the head shows no one "?"').to_have_text("?")


def test_a_key_tapped_in_the_list_closes_it_and_steps(tab: Page) -> None:
    """The head's "?" opens the list of keys, and a tap on its j closes it and steps."""
    keys = tab.locator("#keys")
    tab.locator(".page-head button.help").click()
    expect(keys, "the head's \"?\" didn't open the list of keys").to_be_visible()
    keys.locator("dt kbd", has_text="j").click()
    expect(keys, "a tap on j left the list of keys open over the step").to_be_hidden()
    expect(tab.locator(CURSOR), "a tap on j left the cursor").to_have_text(NAMES[1])


def test_the_question_mark_opens_the_list_where_the_browser_has_no_command(tab: Page) -> None:
    """A browser from before the invoker commands leaves the press to the kit's script."""
    # Such a browser has no commandForElement and does nothing with the attributes,
    # so the page is visited again without the one and its "?" loses the other.
    tab.add_init_script("delete HTMLButtonElement.prototype.commandForElement")
    tab.goto(tab.url)
    control = tab.locator(".page-head button.help")
    control.evaluate('control => control.removeAttribute("command")')
    control.click()
    expect(tab.locator("#keys"), "the kit's script didn't open the list of keys").to_be_visible()


def test_a_documents_keys_answer_a_tap_under_a_hero(browser: Browser, home: str) -> None:
    """A tap on j in a document's hero steps to a part, whose heading takes focus."""
    opened = Opened(browser, f"{home}heron/", SIZES[-1], "dark")
    try:
        opened.page.locator("header .keys kbd", has_text="j").click()
        reached = opened.page.locator(".part h2:focus")
        expect(reached, "a tap on j under a hero didn't step").to_have_count(1)
    finally:
        opened.close()


def test_the_mark_is_drawn_in_each_looks_tint(home: str, tmp_path: Path) -> None:
    """The real kit names a tint for each look, and each look's mark takes its own."""
    assert home, "the home wasn't served"
    mark = (tmp_path / "documents" / "favicon.svg").read_text()
    dark, light = DARK_STROKE.search(mark), LIGHT_STROKE.search(mark)
    assert dark, f"the mark strokes no dark look: {mark}"
    assert light, f"the mark strokes no light look: {mark}"
    theme = (Path(os.environ["WEB_KIT"]) / "theme.css").read_text()
    dark_side, _, light_side = theme.partition(LIGHT)
    assert f"--action: {dark[1]};" in dark_side, f"the dark mark isn't the kit's: {dark[1]}"
    assert f"--action: {light[1]};" in light_side, f"the light mark isn't the kit's: {light[1]}"


def test_return_opens_the_site_the_cursor_is_on(tab: Page, home: str) -> None:
    """Return on the cursor goes to its site."""
    pressing(tab, "j", NAMES[1])
    tab.keyboard.press("Enter")
    expect(tab, "Return didn't open the site under the cursor").to_have_url(f"{home}kestrel/")


def test_coming_up_from_a_site_puts_the_cursor_on_the_site_left(tab: Page, home: str) -> None:
    """A reader come up from a site finds the cursor, and focus with it, on the site they left."""
    pressing(tab, "j j", NAMES[2])
    tab.keyboard.press("Enter")
    expect(tab, "Return didn't open the last site").to_have_url(f"{home}osprey/")
    tab.evaluate("() => location.assign('../')")
    expect(tab, "the way up didn't come to the home").to_have_url(home)
    expect(tab.locator(CURSOR), "the cursor isn't on the site come up from").to_have_text(NAMES[2])
    here = tab.locator('.sites a[aria-current="true"]')
    expect(here, "focus didn't come with the cursor").to_be_focused()
    pressing(tab, "k", NAMES[1])


def test_question_mark_and_f1_open_the_keys_and_escape_closes_them(tab: Page) -> None:
    """? and F1 each open the list of keys, Escape closes it."""
    keys = tab.locator("#keys")
    for key in ["?", "F1"]:
        tab.keyboard.press(key)
        expect(keys, f"{key} didn't open the list of keys").to_be_visible()
        tab.keyboard.press("Escape")
        expect(keys, f"Escape didn't close the list {key} opened").to_be_hidden()


def test_the_arrows_on_the_switch_choose_a_look_and_leave_the_cursor(tab: Page) -> None:
    """On the switch in the list of keys the arrows are its own, a look kept to the next visit."""
    pressing(tab, "j", NAMES[1])
    tab.keyboard.press("?")
    # Down is the cursor's key too, so only the switch's taking it keeps the cursor.
    tab.locator('#keys .switch input[value="system"]').focus()
    tab.keyboard.press("ArrowDown")
    root = tab.locator("html")
    expect(root, "the arrow didn't choose the dark look").to_have_attribute("data-theme", "dark")
    tab.keyboard.press("Escape")
    expect(tab.locator(CURSOR), "the arrow on the switch moved the cursor").to_have_text(NAMES[1])
    pressing(tab, "j", NAMES[2])
    # Visited afresh rather than reloaded, since a reload lets Chromium put the
    # radios back itself.
    tab.goto(tab.url)
    expect(root, "the look chosen didn't hold to the next visit").to_have_attribute(
        "data-theme", "dark"
    )
    dark = tab.locator('.switch input[value="dark"]')
    expect(dark, "the switch forgot its look by the next visit").to_be_checked()


# Each separator's colour beside muted's, as the browser computes both.
SEPARATORS = """() => {
  const probe = document.createElement("span");
  probe.style.color = "var(--muted)";
  document.body.append(probe);
  const muted = getComputedStyle(probe).color;
  probe.remove();
  const drawn = [...document.querySelectorAll(".sep")].map((each) => getComputedStyle(each).color);
  return { muted, drawn };
}"""


@pytest.mark.parametrize("look", LOOKS)
def test_a_separator_is_drawn_in_words_that_read(browser: Browser, home: str, look: str) -> None:
    """The dot between the home's phrases is read with them, so it's muted, not a rule's shade."""
    opened = Opened(browser, home, SIZES[-1], look)
    try:
        expect(opened.page.locator(CURSOR), "the home drew no sites").to_have_text(NAMES[0])
        said = opened.page.evaluate(SEPARATORS)
        assert said["drawn"], f"the home drew no separator to judge in the {look} look"
        assert all(each == said["muted"] for each in said["drawn"]), (
            f"a separator on the home wasn't drawn in muted in the {look} look: {said}"
        )
    finally:
        opened.close()


@pytest.mark.parametrize("look", LOOKS)
@pytest.mark.parametrize("size", SIZES, ids=[f"{width}px" for width, _ in SIZES])
def test_the_home_passes_the_skills_page_checks(
    browser: Browser, home: str, size: tuple[int, int], look: str
) -> None:
    """The web-design skill's checks find nothing on the home at either width in either look."""
    opened = Opened(browser, home, size, look)
    expect(opened.page.locator(CURSOR), "the home drew no sites").to_have_text(NAMES[0])
    opened.passes_the_skills_checks()
    opened.close()


def test_the_skills_checks_wait_for_a_face_on_its_way(
    browser: Browser, home: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The skill's checks measure nothing while a face is on its way, and pass once it's in."""
    held: list[Route] = []

    def hold(route: Route) -> None:
        held.append(route)

    opened = Opened(browser, home, SIZES[-1], "light")
    expect(opened.page.locator(CURSOR), "the home drew no sites").to_have_text(NAMES[0])
    opened.page.route("**/late.woff2", hold)
    opened.page.evaluate(LATE_FACE)
    with monkeypatch.context() as sooner:
        sooner.setattr("live_page.CAPPED_MS", SOON_MS)
        with pytest.raises(AssertionError, match="short a face"):
            opened.passes_the_skills_checks()
    assert len(held) == 1, f"the page asked for its late face {len(held)} times"
    held[0].fulfill(path=Path(os.environ["WEB_KIT"]) / "fonts" / "fraunces.woff2")
    opened.passes_the_skills_checks()
    opened.close()


def test_with_scripts_off_the_home_stands_in_the_kits_faces(browser: Browser, home: str) -> None:
    """A tab with scripts off reads the home, its title set in a face the kit brought.

    On a machine with no font at all such a tab loses every face the kit names
    and dies laying out the title, so the checks keep a font at hand as a
    person's machine does.
    """
    context = browser.new_context(java_script_enabled=False)
    page = context.new_page()
    page.goto(home)
    lost = [face for face in page.evaluate(FACES_SAID) if face.endswith(":error")]
    assert not lost, f"with scripts off the home lost a face the kit brought: {lost}"
    tall = page.evaluate("() => document.querySelector('h1').getBoundingClientRect().height")
    assert tall > 0, "with scripts off the home's title was laid with no height"
    context.close()
