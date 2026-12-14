"""The web-design skill's keys probe (skill/help.js), held to a page's keys taking no room.

A page of either kind shows one quiet "?" and nothing more of its keys: the ? key
and that control each open a Keys list, the list holds the switch between
the looks, the list closes when asked, and no line of key help or switch is
drawn on the page: none in what frames it, and among its own words no line of
the keys its list names. The skill
once asked every page for a key line and the switch in its head, and a page
that carried both was turned down on 11 December 2026. Each case opens a
small page that keeps one of those or breaks it and runs the probe on it as
a page's gate does. The first probe (skill/gate.js) once asked for that key
line, so the last cases run it on the same pages and read only its lines
about the Keys list and the switch: it asks for neither a key line nor a
switch in the head, and still asks every page, an interface too, for the
list and a switch in it or on the page. What a real Escape does to each
form of list is asked of a browser in gate-escape-test.py, of the one rule
both probes share (skill/seen.js); here the keys probe is held to using it
and to its own words. The probes' path comes from WEB_SKILL, as the check
running this sets it, and their browser and tab from probe_browser.py,
loaded as a plugin.
"""

import os
from pathlib import Path
from typing import TYPE_CHECKING

from probe_browser import text_of

if TYPE_CHECKING:
    from playwright.sync_api import Page

PROBE = text_of("help.js")
GATE = text_of("gate.js")
ORIGIN = "http://help.test/"
# What the keys probe says, each line's opening.
SWITCH_OUT = "the switch inside the Keys list, not drawn on the page: "
KEY_HELP = "no line of key help on the page: "
CONTROLS = 'one quiet control showing "?", which opens the Keys list: it has '
ASK_DEAD = 'the "?" control opening the Keys list when pressed'
AT_REST = "a Keys list that waits for ?: "
STAYS_OPEN = "a Keys list that closes when asked: "
# What the first probe says of a page's Keys list and its switch.
NO_SWITCH = "the switch, in the Keys list"
NO_LIST = "a Keys list, headed Keys, that ? opens"
KEY_LINE = "the key line"

SKIP = '<a class="skip" href="#main">Skip to the page</a>'
SWITCH = (
    '<div class="switch" role="radiogroup" aria-label="Theme">'
    '<label><input type="radio" name="theme" value="light">Light</label>'
    '<label><input type="radio" name="theme" value="dark">Dark</label></div>'
)
# The control as craft.md writes it: the browser opens the list it names.
CONTROL = (
    '<button type="button" class="help" aria-label="? Keys and look" commandfor="keys" '
    'command="show-modal">?</button>'
)
# The control over a card, as craft.md writes it since 14 December 2026: the browser shows
# the popover it names, and puts it away on a real Escape.
CARD_CONTROL = (
    '<button type="button" class="help" aria-label="? Keys and look" '
    'popovertarget="keys">?</button>'
)
# The same control left to the page's script.
PLAIN_CONTROL = '<button type="button" class="help" aria-label="? Keys and look">?</button>'
HELP = (
    '<p class="keys"><kbd>j</kbd> and <kbd>k</kbd> step from part to part, and '
    "<kbd>?</kbd> lists every key</p>"
)
# The ? key opens and shuts the list, as a page's script does.
BY_KEY = """
  document.addEventListener("keydown", (event) => {
    const keys = document.getElementById("keys");
    if (event.key === "?") {
      if (keys.open) { keys.close(); } else { keys.showModal(); }
    }
  });
"""
# A page that builds its list only when asked, by the key or the control.
BUILT_WHEN_ASKED = f"""
  const open = () => {{
    const list = document.createElement("section");
    list.id = "keys";
    list.innerHTML = `<h2>Keys</h2>{SWITCH}`;
    document.body.append(list);
  }};
  document.addEventListener("keydown", (event) => {{
    const list = document.getElementById("keys");
    if (event.key === "?" && list === null) {{
      open();
    }} else if (event.key === "Escape" || event.key === "?") {{
      list?.remove();
    }}
  }});
  document.querySelector(".help").addEventListener("click", open);
"""
# A page whose own script refuses Escape and hides nothing, in the way a script still may:
# by the key's name, or by its old number alone.
REFUSES = """
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") { event.preventDefault(); }
  });
"""
REFUSES_BY_NUMBER = """
  document.addEventListener("keydown", (event) => {
    if (event.keyCode === 27) { event.preventDefault(); }
  });
"""
# What the probe says keeps a list up, after its line that the list stayed open.
REFUSED = "the page's own keydown refused the key"
MANUAL = "its popover is manual"
INTERFACE = ' data-kind="interface"'


def listed(inside: str = SWITCH) -> str:
    """Give the Keys list as a dialog holding its keys and `inside`."""
    return (
        '<dialog id="keys"><h2>Keys</h2><dl><div><dt><kbd>j</kbd> <kbd>k</kbd></dt>'
        "<dd>Next part, previous part</dd></div>"
        f"<div><dt><kbd>?</kbd></dt><dd>Show or hide this list</dd></div></dl>{inside}"
        '<form method="dialog"><button>Close</button></form></dialog>'
    )


def carded(popover: str = "", heading: str = "<h2>Keys</h2>") -> str:
    """Give the Keys list as a card, a popover of the kind `popover` says, holding the switch."""
    return (
        f'<div class="keylist" id="keys" popover{popover}>{heading}<dl><div>'
        "<dt><kbd>j</kbd> <kbd>k</kbd></dt><dd>Next part, previous part</dd></div></dl>"
        f"{SWITCH}</div>"
    )


def why(found: list[str]) -> str:
    """Give what the probe's one line says keeps the list up, after saying that it stayed."""
    assert len(found) == 1, found
    assert found[0].startswith(STAYS_OPEN), found
    return found[0].partition("; ")[2]


def opened(tab: Page, body: str, script: str, kind: str) -> None:
    """Open a page of `kind` whose body is `body`, run by `script`."""
    page = (
        f'<!doctype html><html lang="en-CA"{kind}><head><title>A page</title></head>'
        f"<body>{body}<script>{script}</script></body></html>"
    )
    sent = "text/html; charset=utf-8"
    tab.route("**/*", lambda route: route.fulfill(status=404, body=""))
    tab.route(ORIGIN, lambda route: route.fulfill(content_type=sent, body=page))
    tab.goto(ORIGIN)


def probed(tab: Page, body: str, script: str = BY_KEY, kind: str = "") -> list[str]:
    """Give what the keys probe answers on a page of `kind` whose body is `body`."""
    opened(tab, body, script, kind)
    return list(tab.evaluate(PROBE))


def gated(tab: Page, body: str, script: str = BY_KEY, kind: str = "") -> list[str]:
    """Give what the first probe says of the same page's Keys list, switch and key line.

    A page this small lacks much else the first probe asks for.
    """
    opened(tab, body, script, kind)
    return [line for line in tab.evaluate(GATE) if line.startswith((NO_SWITCH, NO_LIST, KEY_LINE))]


def read(head: str = CONTROL, words: str = "", keys: str | None = None, foot: str = "") -> str:
    """Give a page to read: `head` in its header, `words` in its main part, then its Keys list."""
    return (
        f'{SKIP}<header>{head}<h1>A page</h1></header><main id="main">{words}</main>{foot}'
        f"{listed() if keys is None else keys}"
    )


def test_one_quiet_mark_over_a_list_holding_the_switch_passes(tab: Page) -> None:
    """The page craft.md writes: the keys unannounced, and "?" opening the list by itself."""
    assert probed(tab, read()) == []


def test_the_list_is_left_closed_and_focus_where_it_was(tab: Page) -> None:
    """The probe opens the list to look in it, and leaves the page as a reader found it."""
    assert probed(tab, read()) == []
    assert tab.evaluate("document.getElementById('keys').open") is False
    assert tab.evaluate("document.activeElement === document.body") is True


def test_a_mark_the_pages_script_answers_passes(tab: Page) -> None:
    """A browser from before the invoker commands has the page's script open the list."""
    script = BY_KEY + (
        'document.querySelector(".help").addEventListener("click", () => '
        'document.getElementById("keys").showModal());'
    )
    assert probed(tab, read(head=PLAIN_CONTROL), script) == []


def test_a_card_the_browser_shows_and_puts_away_passes(tab: Page) -> None:
    """The probe's made-up Escape reaches no browser, and a browser is what closes this list."""
    assert probed(tab, read(head=CARD_CONTROL, keys=carded()), "") == []
    assert tab.evaluate("document.getElementById('keys').matches(':popover-open')") is False


def test_a_hint_card_the_browser_puts_away_passes(tab: Page) -> None:
    """A browser that knows a hint popover puts it away on Escape as it does an auto one."""
    assert probed(tab, read(head=CARD_CONTROL, keys=carded('="hint"')), "") == []


def test_a_card_whose_heading_sits_in_a_head_of_its_own_holds_its_switch(tab: Page) -> None:
    """The card is the list, however deep in it the heading sits, as a dialog is."""
    keys = carded(heading="<header><h2>Keys</h2></header>")
    assert probed(tab, read(head=CARD_CONTROL, keys=keys), "") == []


def test_a_card_no_escape_puts_away_is_named(tab: Page) -> None:
    """A browser leaves a manual popover up on Escape, and this page's script does too."""
    keys = carded('="manual"')
    found = probed(tab, read(head=CARD_CONTROL, keys=keys), "")
    assert why(found).startswith(MANUAL), found


def test_a_card_whose_page_refuses_escape_is_named(tab: Page) -> None:
    """A browser puts no popover away on an Escape the page's own script refused."""
    for script in (REFUSES, REFUSES_BY_NUMBER):
        found = probed(tab, read(head=CARD_CONTROL, keys=carded()), script)
        assert why(found).startswith(REFUSED), found
        assert tab.evaluate("document.getElementById('keys').matches(':popover-open')") is True


def test_a_dialog_whose_page_refuses_escape_is_named(tab: Page) -> None:
    """A browser closes no modal dialog on an Escape the page's own script refused."""
    found = probed(tab, read(), REFUSES)
    assert why(found).startswith(REFUSED), found


def test_a_dialog_closed_by_none_is_named(tab: Page) -> None:
    """A browser leaves up on Escape a modal dialog written closedby="none"."""
    keys = listed().replace('<dialog id="keys">', '<dialog id="keys" closedby="none">')
    found = probed(tab, read(keys=keys), "")
    assert why(found).startswith('its dialog is closedby="none"'), found


def test_the_probe_run_before_what_it_shares_says_so_and_opens_nothing(tab: Page) -> None:
    """Without seen.js it has no Escape to press, so it opens no list it couldn't close."""
    opened(tab, read(), BY_KEY, "")
    alone = (Path(os.environ["WEB_SKILL"]) / "help.js").read_text()
    found = list(tab.evaluate(alone))
    assert len(found) == 1, found
    assert found[0].startswith("this probe run after seen.js"), found
    assert not tab.evaluate('document.getElementById("keys").open'), "it opened the list"


def test_a_dialog_that_refuses_its_cancel_is_named(tab: Page) -> None:
    """A dialog holding work refuses the cancel an Escape sends it; a Keys list holds none."""
    keys = listed().replace(
        '<dialog id="keys">', '<dialog id="keys" oncancel="event.preventDefault()">'
    )
    found = probed(tab, read(keys=keys), "")
    assert why(found).startswith("its dialog refused the cancel"), found


def test_a_list_that_stays_open_is_named(tab: Page) -> None:
    """A list only its own button closes is left over the page for every probe after this one."""
    keys = '<section id="keys" hidden><h2>Keys</h2><dl><dt><kbd>j</kbd></dt></dl>' + SWITCH
    keys += '<button type="button">Close</button></section>'
    script = (
        'document.querySelector(".help").addEventListener("click", () => '
        '{ document.getElementById("keys").hidden = false; });'
    )
    found = probed(tab, read(head=PLAIN_CONTROL, keys=keys), script)
    assert why(found) == "", found
    refused = probed(tab, read(head=PLAIN_CONTROL, keys=keys), script + REFUSES)
    assert why(refused) == "", "no browser closes a plain list, so no refused key keeps it up"


def test_a_heading_drawn_for_the_eye_and_the_ear_is_the_keys_list(tab: Page) -> None:
    """The list's heading is read as the first probe reads it, so the two see one list."""
    twice = '<h2><span aria-hidden="true">Keys</span><span class="sr">Keys</span></h2>'
    keys = listed().replace("<h2>Keys</h2>", twice)
    assert twice in keys, "the list's heading wasn't replaced"
    assert probed(tab, read(keys=keys)) == []
    assert gated(tab, read(keys=keys)) == []


def test_a_tab_that_isnt_drawn_still_gets_its_answer(tab: Page) -> None:
    """A hidden tab is given no frames, and the wait for a list that never opens still ends."""
    never = "window.requestAnimationFrame = () => 0;"
    found = probed(tab, read(head=PLAIN_CONTROL), BY_KEY + never)
    assert len(found) == 1, found
    assert found[0].startswith(ASK_DEAD), found
    # The first probe waits the same way, for a list its ? never opens.
    bare = f'{SKIP}<header><h1>A page</h1></header><main id="main"></main>'
    found = gated(tab, bare, script=never, kind=INTERFACE)
    assert [line.split(":")[0] for line in found] == [NO_LIST, NO_SWITCH], found


def test_a_mark_that_opens_nothing_is_named(tab: Page) -> None:
    """A "?" a finger presses to no effect leaves a phone with no way to the switch."""
    found = probed(tab, read(head=PLAIN_CONTROL))
    assert len(found) == 1, found
    assert found[0].startswith(ASK_DEAD), found


def test_a_page_with_no_mark_or_two_is_named(tab: Page) -> None:
    assert probed(tab, read(head="")) == [f"{CONTROLS}0"]
    assert probed(tab, read(head=CONTROL, foot=CONTROL)) == [f"{CONTROLS}2"]


def test_the_word_keys_beside_its_key_is_the_one_control(tab: Page) -> None:
    """The head accepted on 11 December 2026 says "Keys" and draws the key beside it."""
    worded = CONTROL.replace(">?</button>", ">Keys <kbd>?</kbd></button>")
    assert probed(tab, read(head=worded)) == []
    wordy = CONTROL.replace(">?</button>", ">Every key <kbd>?</kbd></button>")
    assert probed(tab, read(head=wordy)) == [f"{CONTROLS}0"]
    other = CONTROL.replace(">?</button>", ">Keys <kbd>k</kbd></button>")
    assert probed(tab, read(head=other)) == [f"{CONTROLS}0"]


def test_a_button_inside_the_keys_list_is_not_the_mark(tab: Page) -> None:
    """Only a control on the page opens the list; one in it can't."""
    inside = f'{SWITCH}<button type="button">?</button>'
    assert probed(tab, read(head="", keys=listed(inside))) == [f"{CONTROLS}0"]


def test_the_switch_drawn_in_the_head_is_named(tab: Page) -> None:
    """The head the skill once asked for, whether or not the list holds a switch too."""
    for keys in (listed(""), listed()):
        found = probed(tab, read(head=CONTROL + SWITCH, keys=keys))
        assert len(found) == 1, found
        assert found[0].startswith(SWITCH_OUT), found


def test_the_switch_drawn_on_a_page_with_no_mark_is_named_beside_it(tab: Page) -> None:
    held, asks = probed(tab, read(head=SWITCH))
    assert held.startswith(SWITCH_OUT), held
    assert asks == f"{CONTROLS}0"


def test_a_list_holding_no_switch_is_named(tab: Page) -> None:
    found = probed(tab, read(keys=listed("")))
    assert len(found) == 1, found
    assert found[0].startswith(SWITCH_OUT), found


def test_a_switch_the_list_holds_only_once_asked_for_passes(tab: Page) -> None:
    """A page that builds its list when asked has no switch at rest, and still holds one."""
    assert probed(tab, read(head=PLAIN_CONTROL, keys=""), BUILT_WHEN_ASKED) == []
    assert tab.evaluate("document.getElementById('keys')") is None


def test_a_line_of_key_help_is_named_wherever_it_sits(tab: Page) -> None:
    """In the head, or under the page's words where Joel scanned it, it only takes room."""
    for body in (read(head=CONTROL + HELP), read(foot=f"<footer>{HELP}</footer>")):
        found = probed(tab, body)
        assert len(found) == 1, found
        assert found[0].startswith(KEY_HELP), found


def test_a_keycap_naming_the_keys_list_is_key_help_without_the_kits_class(tab: Page) -> None:
    found = probed(tab, read(head=f"{CONTROL}<p>Press <kbd>?</kbd> for the keys.</p>"))
    assert len(found) == 1, found
    assert found[0].startswith(KEY_HELP), found


def test_a_plain_line_of_keys_in_the_foot_is_key_help(tab: Page) -> None:
    """What a builder off the kit writes: no class of the kit's, and no keycap naming ?."""
    line = "<p><kbd>j</kbd> and <kbd>k</kbd> step from part to part</p>"
    found = probed(tab, read(foot=f"<footer>{line}</footer>"))
    assert len(found) == 1, found
    assert found[0].startswith(KEY_HELP), found


def test_a_line_of_the_pages_own_keys_opening_its_words_is_key_help(tab: Page) -> None:
    """Moved into the page's words it is the same line: each key is one the Keys list names."""
    line = "<p><kbd>j</kbd> and <kbd>k</kbd> step from part to part</p>"
    found = probed(tab, read(words=line))
    assert len(found) == 1, found
    assert found[0].startswith(KEY_HELP), found
    other = "<p>In the pager, <kbd>j</kbd> and <kbd>q</kbd> step down and leave.</p>"
    assert probed(tab, read(words=other)) == [], "q is no key of this page's"


def test_a_hint_an_interface_shows_only_on_approach_is_no_key_help(tab: Page) -> None:
    """Read at rest, a drawer's keys that wait for focus aren't drawn, so aren't counted."""
    drawer = (
        '<aside><p style="visibility: hidden"><kbd>j</kbd> <kbd>k</kbd> step</p></aside>'
        "<section hidden><p><kbd>j</kbd> and <kbd>k</kbd> step</p></section>"
    )
    assert probed(tab, read(words=drawer), kind=INTERFACE) == []
    at_rest = drawer.replace(' style="visibility: hidden"', "")
    found = probed(tab, read(words=at_rest), kind=INTERFACE)
    assert len(found) == 1, found
    assert found[0].startswith(KEY_HELP), found


def test_a_question_mark_keycap_in_the_pages_words_is_no_key_help(tab: Page) -> None:
    """A page about a tool says that tool's keys, ? among them, by its place and not its letter."""
    words = (
        "<p>In the pager, <kbd>?</kbd> shows its help.</p>"
        '<dl class="keys"><dt><kbd>q</kbd> <kbd>ZZ</kbd></dt><dd>Leave the pager</dd></dl>'
    )
    assert probed(tab, read(words=words)) == []


def test_a_keycap_on_a_control_is_that_controls_own(tab: Page) -> None:
    """A button in the head that shows its key is no line of help."""
    finds = '<button type="button">Find <kbd>/</kbd></button>'
    assert probed(tab, read(head=CONTROL + finds)) == []


def test_the_kits_line_of_keys_is_key_help_without_naming_the_keys_list(tab: Page) -> None:
    line = '<p class="keys"><kbd>j</kbd> and <kbd>k</kbd> step from part to part</p>'
    found = probed(tab, read(head=CONTROL + line))
    assert len(found) == 1, found
    assert found[0].startswith(KEY_HELP), found


def test_a_keycap_in_the_pages_words_or_on_the_mark_is_no_key_help(tab: Page) -> None:
    """A page says a tool's keys where it explains them, and the mark may be drawn as a keycap."""
    control = (
        '<button type="button" class="help" aria-label="? Keys and look" commandfor="keys" '
        'command="show-modal"><kbd>?</kbd></button>'
    )
    words = "<p>Press <kbd>q</kbd> to leave the pager.</p>"
    assert probed(tab, read(head=control, words=words)) == []


def test_a_keys_list_drawn_on_the_page_is_named_once(tab: Page) -> None:
    """A list at rest in a page's foot is key help by another name, and what it holds isn't."""
    foot = (
        "<footer><h2>Keys</h2><p><kbd>j</kbd> Next part</p><p><kbd>?</kbd> Show this list</p>"
        f'<button type="button">?</button>{SWITCH}</footer>'
    )
    found = probed(tab, read(foot=foot, keys=""))
    assert len(found) == 1, found
    assert found[0].startswith(AT_REST), found


def test_an_interface_is_asked_for_the_same(tab: Page) -> None:
    """The live sites' old quiet row, a key line over the switch, fails as a page to read's does."""
    quiet = f'<div class="quiet">{HELP}{SWITCH}</div>'
    body = f'{SKIP}<header><h1>A page</h1>{quiet}</header><main id="main"></main>{listed("")}'
    found = probed(tab, body, kind=INTERFACE)
    assert [line.split(":")[0] + ": " for line in found[:2]] == [KEY_HELP, SWITCH_OUT], found
    assert found[2:] == [f"{CONTROLS}0"], found
    assert probed(tab, read(), kind=INTERFACE) == []


def test_the_first_probe_asks_no_page_for_a_key_line_or_a_switch_in_its_head(tab: Page) -> None:
    """What it once failed a page without, it no longer names."""
    assert gated(tab, read()) == []
    assert gated(tab, read(head=PLAIN_CONTROL, keys=""), BUILT_WHEN_ASKED) == []


def test_the_first_probe_still_asks_every_page_for_a_keys_list_and_a_switch(tab: Page) -> None:
    found = gated(tab, read(keys=listed("")))
    assert len(found) == 1, found
    assert found[0].startswith(NO_SWITCH), found
    bare = f'{SKIP}<header><h1>A page</h1></header><main id="main"></main>'
    found = gated(tab, bare, script="", kind=INTERFACE)
    assert [line.split(":")[0] for line in found] == [NO_LIST, NO_SWITCH]
