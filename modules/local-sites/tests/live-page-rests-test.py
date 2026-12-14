"""How a live page is held to what it shows at rest, by what the skill's rest.js answered.

Each case gives a tab that was never opened an address, a window and the
lines the probe would answer, and reads what the hold says: a page not on
the list keeps every rule, a page on it shows exactly the rules of its entry
at that width, a rule listed as broken only at times may show and isn't
owed, and a test that opened the page with nothing feeding it owes none of
them. The lists here are the case's own, so these hold as the real ones
shrink. Two more give the tab a page standing in for the browser's: one
that never shows fails naming its window and look, a probe is run after
what the probes share (the skill's seen.js), as one text, and a probe
that answers no list of lines fails naming itself.
"""

from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import live_page
import pytest
from live_page import BAND, BOX, EDGES, EXPLAINS, HEAD_TALL, OVER, SIZES, TWICE, Opened
from playwright.sync_api import TimeoutError as PlaywrightTimeoutError

if TYPE_CHECKING:
    from pathlib import Path

PHONE, DESK = SIZES[0], SIZES[-1]
LEGEND = f'{EXPLAINS}: "Solid is a shoal sounded" stands on the working surface'
REPEAT = f'{TWICE}: "KESTRL learns to hover" is drawn twice within one window'
CUT = f"{HEAD_TALL}: the first row to act on starts 773 px down a first window of 844 px"
MET = f'{OVER}: the drawn words "up" and "1122 days, 23 hours ago" overlap by 9 px'


@pytest.fixture(autouse=True)
def listed(monkeypatch: pytest.MonkeyPatch) -> None:
    """List one page breaking two rules on a phone and one at a desk, and one at times."""
    still = {"shoals": {PHONE[0]: frozenset({EXPLAINS, HEAD_TALL}), DESK[0]: frozenset({EXPLAINS})}}
    monkeypatch.setattr(live_page, "AT_REST_STILL", still)
    monkeypatch.setattr(live_page, "AT_REST_AT_TIMES", {"network": {DESK[0]: frozenset({OVER})}})


def tab(under: str, size: tuple[int, int]) -> Opened:
    """Give a tab on the page mounted `under`, at `size`, without opening it."""
    opened = Opened.__new__(Opened)
    opened.address = f"http://sites.localhost:8080/{under}"
    opened.size, opened.look = size, "dark"
    return opened


def rests(under: str, size: tuple[int, int], found: list[str], *, fed: bool = True) -> None:
    """Hold the page mounted `under` to `found`, as passes_the_skills_checks does."""
    tab(under, size).holds_at_rest(found, fed=fed)


def test_a_page_not_on_the_list_keeps_every_rule() -> None:
    """A page with no entry, at the root or one that joins later, has nothing to lean on."""
    rests("", DESK, [])
    rests("tides/", PHONE, [])
    with pytest.raises(AssertionError, match=r"rest\.js at \(1440, 900\) in the dark look found"):
        rests("", DESK, [LEGEND])
    with pytest.raises(AssertionError, match="explains at rest"):
        rests("tides/#cell=kestrl", PHONE, [LEGEND])


def test_a_listed_page_showing_its_entry_passes_at_each_width() -> None:
    """What was measured when the list was made is what the page may still show."""
    rests("shoals/", PHONE, [LEGEND, CUT])
    rests("shoals/#cell=kestrl", DESK, [LEGEND])


def test_a_fault_not_in_a_pages_entry_fails_naming_only_what_is_new() -> None:
    """A page on the list for one rule isn't excused another, nor a phone's rule at a desk."""
    with pytest.raises(AssertionError) as new:
        rests("shoals/", PHONE, [LEGEND, REPEAT, CUT])
    assert "said twice" in str(new.value)
    assert "explains at rest" not in str(new.value)
    with pytest.raises(AssertionError, match="head too tall"):
        rests("shoals/", DESK, [LEGEND, CUT])


def test_a_rule_a_page_now_keeps_comes_off_its_entry() -> None:
    """A mended page that stayed listed could slip back unseen."""
    with pytest.raises(AssertionError) as mended:
        rests("shoals/", PHONE, [LEGEND])
    said = str(mended.value)
    assert "the page under /shoals no longer shows ['head too tall']" in said, said
    assert "take that off its entry at this width in live_page.py's AT_REST_STILL" in said, said


def test_a_rule_broken_only_at_times_may_show_and_is_not_owed() -> None:
    """A drawn age runs into its neighbour for the hours it is long, and clears it after."""
    rests("network/", DESK, [MET])
    rests("network/", DESK, [])
    with pytest.raises(AssertionError, match="words over words"):
        rests("network/", PHONE, [MET])
    with pytest.raises(AssertionError, match="explains at rest"):
        rests("network/", DESK, [MET, LEGEND])


def test_a_page_opened_with_nothing_feeding_it_owes_no_rule_and_gains_none() -> None:
    """A list that isn't drawn can't be cut, but a legend not listed is still one."""
    rests("shoals/", PHONE, [], fed=False)
    rests("shoals/", PHONE, [LEGEND], fed=False)
    with pytest.raises(AssertionError, match="said twice"):
        rests("shoals/", PHONE, [REPEAT], fed=False)


def test_the_real_list_names_only_the_probes_rules_at_the_two_windows() -> None:
    """A rule misspelt, or a width no test opens, would excuse nothing and hide nothing."""
    rules = {EXPLAINS, TWICE, HEAD_TALL, EDGES, BAND, BOX, OVER}
    for real in REAL:
        for mount, widths in real.items():
            assert set(widths) <= {PHONE[0], DESK[0]}, mount
            for width, still in widths.items():
                assert still, f"{mount} at {width} lists nothing: leave the width out"
                assert still <= rules, f"{mount} at {width} lists {sorted(still - rules)}"


@dataclass
class StandIn:
    """A page in the browser's place: it keeps what it was asked to run, and may never show."""

    shown: bool
    answers: object = field(default_factory=list)
    ran: list[str] = field(default_factory=list)

    def wait_for_function(self, _expression: str, *, arg: object = None, timeout: float) -> None:
        """Wait for nothing where the page is shown, and run out of time where it isn't."""
        del arg
        if not self.shown:
            late = f"Timeout {timeout}ms exceeded."
            raise PlaywrightTimeoutError(late)

    def evaluate(self, expression: str, _arg: object = None) -> object:
        """Keep `expression` and answer as told, which is as a probe that found nothing."""
        self.ran.append(expression)
        return self.answers


def test_a_page_never_shown_fails_naming_its_window_and_look(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A bare timeout names neither, and which of a page's four tabs stayed unseen is the lead."""
    opened, page = tab("shoals/", PHONE), StandIn(shown=False, answers="unseen")
    monkeypatch.setattr(opened, "page", page, raising=False)
    unseen = r"the page was unseen past its cap, 10000 ms, at \(390, 844\) in the dark look"
    with pytest.raises(AssertionError, match=unseen):
        opened.passes_the_skills_checks()
    # Asked anew, a page that came good as its cap ran out would name nothing.
    assert live_page.HELD_BY not in page.ran, "what held the page was asked anew, past the wait"


def test_a_probe_is_run_after_what_the_probes_share(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """Each file ends as an expression, so the two go as one text with a semicolon between."""
    (tmp_path / "seen.js").write_text("(() => { globalThis.webSkill = {}; })()\n")
    (tmp_path / "rest.js").write_text("(() => [])()\n")
    monkeypatch.setenv("WEB_SKILL", str(tmp_path))
    opened, page = tab("shoals/", PHONE), StandIn(shown=True)
    monkeypatch.setattr(opened, "page", page, raising=False)
    assert opened.probed("rest.js") == []
    assert page.ran == ["(() => { globalThis.webSkill = {}; })()\n;\n(() => [])()\n"]


def test_a_probe_answering_no_list_fails_naming_itself(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """A string read as a list is its letters, and nothing at all fails far from its probe."""
    for name in ("seen.js", "rest.js"):
        (tmp_path / name).write_text("(() => undefined)()\n")
    monkeypatch.setenv("WEB_SKILL", str(tmp_path))
    for answer in ("no main", None):
        opened = tab("shoals/", DESK)
        monkeypatch.setattr(opened, "page", StandIn(shown=True, answers=answer), raising=False)
        said = rf"rest\.js at \(1440, 900\) in the dark look answered {answer!r}, not a list"
        with pytest.raises(AssertionError, match=said):
            opened.probed("rest.js")


# The lists as live_page.py holds them, read before any case replaces them.
REAL = [dict(live_page.AT_REST_STILL), dict(live_page.AT_REST_AT_TIMES)]
