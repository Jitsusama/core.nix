"""What lab_traces.py reads from Qt profiler traces written by hand, off any niri.

The keys lab is the only other place it runs, built only when asked for, and its figures rest on
this arithmetic, so a call read as the wrong opening, a range split on the wrong side of where
an opening's work was done, or two traces' searches taken for one would pass unseen.
"""

from __future__ import annotations

import xml.etree.ElementTree as ET
from typing import TYPE_CHECKING
from xml.sax.saxutils import escape

import pytest
from lab_traces import (
    Opening,
    gathered,
    openings,
    portions,
    profiled,
    readable,
    settled,
    windowed,
)

if TYPE_CHECKING:
    from pathlib import Path

    from lab_traces import Spans

# A millisecond in the trace's clock, which counts nanoseconds.
MS = 1_000_000

# An event: its kind, the file it's in and its details, which for a function is its name.
Event = tuple[str, str, str]
# A range of an event: its start and how long it took, in ms, and its event's index.
Range = tuple[float, float, int]

LAUNCHER = "qs:@/qs/Launcher.qml"
ELSEWHERE = "qs:@/qs/Other.qml"

# A whole opening: toggled() wakes it, the root's open handler (inside a binding hearing `open`)
# does its work up to openWorkDone, which returns at 5 ms, and another handler settles after.
WHOLE_EVENTS: list[Event] = [
    ("Javascript", LAUNCHER, "toggled"),
    ("Javascript", LAUNCHER, "wakeOpen"),
    ("Binding", ELSEWHERE, "open"),
    ("HandlingSignal", LAUNCHER, "onOpenChanged"),
    ("Javascript", LAUNCHER, "openWorkDone"),
    ("HandlingSignal", ELSEWHERE, "onSettled"),
]
WHOLE_RANGES: list[Range] = [
    (0, 10, 0),
    (1, 1, 1),
    (2, 5, 2),
    (2.5, 2.5, 3),
    (4, 1, 4),
    (7.5, 1.5, 5),
]
# Where its work was done, and what each place took of its own either side of it.
DONE = 5.0
TOGGLED_WORKING = 1.0
TOGGLED_SETTLING = 1.5
BINDING_WORKING = 0.5
BINDING_SETTLING = 2.0
HANDLER_WORKING = 1.5
SETTLED = 1.5

# A search, its time before it gathers spent in a binding.
SEARCH_EVENTS: list[Event] = [
    ("Javascript", LAUNCHER, "search"),
    ("Binding", ELSEWHERE, "typed"),
]
SEARCH_RANGES: list[Range] = [(0, 5, 0), (1, 1, 1)]


def written(folder: Path, name: str, events: list[Event], ranges: list[Range]) -> Path:
    """Write a trace as qmlprofiler does, holding only what lab_traces.py reads."""
    described = "".join(
        f'<event index="{index}"><type>{kind}</type><filename>{escape(where)}</filename>'
        f"<line>{index + 1}</line><details>{escape(details)}</details></event>"
        for index, (kind, where, details) in enumerate(events)
    )
    ranged = "".join(
        f'<range startTime="{round(start * MS)}" duration="{round(took * MS)}"'
        f' eventIndex="{index}"/>'
        for start, took, index in ranges
    )
    trace = folder / name
    trace.write_text(
        f'<?xml version="1.0"?><trace version="1.02"><eventData>{described}</eventData>'
        f"<profilerDataModel>{ranged}</profilerDataModel></trace>"
    )
    return trace


def own(spans: Spans, span: str, details: str) -> float:
    """Give the own time, in ms, of the place whose details these are, in that span."""
    return sum(spent.own for place, spent in spans[span].items() if place.endswith(f" {details}"))


def counted(spans: Spans, span: str, details: str) -> int:
    """Give how often the place whose details these are ran in that span."""
    return sum(spent.count for place, spent in spans[span].items() if place.endswith(f" {details}"))


def test_a_whole_first_opening_is_split_where_its_work_was_done(tmp_path: Path) -> None:
    spans, said = settled(written(tmp_path, "whole.qtd", WHOLE_EVENTS, WHOLE_RANGES), fresh=True)
    wanted = f"whole-first: toggled 10.00 ms, working {DONE:.2f}, settling {10 - DONE:.2f}"
    assert said[0].startswith(wanted), f"the opening was said as {said}"
    assert own(spans, "whole-first-working", "toggled") == pytest.approx(TOGGLED_WORKING), (
        f"toggled's own working, less what it called, was {spans['whole-first-working']}"
    )
    assert own(spans, "whole-first-settling", "toggled") == pytest.approx(TOGGLED_SETTLING), (
        f"toggled's own settling, less what it called, was {spans['whole-first-settling']}"
    )
    assert own(spans, "whole-first-working", "onOpenChanged") == pytest.approx(HANDLER_WORKING), (
        f"the open handler's own, less openWorkDone, was {spans['whole-first-working']}"
    )
    assert own(spans, "whole-first-settling", "onSettled") == pytest.approx(SETTLED), (
        f"the handler after the work was done had {spans['whole-first-settling']}"
    )


def test_a_range_straddling_where_the_work_was_done_is_split_there_and_counted_once(
    tmp_path: Path,
) -> None:
    spans, _ = settled(written(tmp_path, "whole.qtd", WHOLE_EVENTS, WHOLE_RANGES), fresh=True)
    working = own(spans, "whole-first-working", "open")
    settling = own(spans, "whole-first-settling", "open")
    assert [working, settling] == pytest.approx([BINDING_WORKING, BINDING_SETTLING]), (
        f"the binding straddling it spent {working} working and {settling} settling"
    )
    runs = (
        counted(spans, "whole-first-working", "open"),
        counted(spans, "whole-first-settling", "open"),
    )
    assert runs == (1, 0), f"the binding, starting before it, ran {runs} times either side"


def test_a_place_that_ran_only_on_one_side_stands_only_in_that_half(tmp_path: Path) -> None:
    spans, _ = settled(written(tmp_path, "whole.qtd", WHOLE_EVENTS, WHOLE_RANGES), fresh=True)
    working_only = [
        place for place in spans["whole-first-settling"] if place.endswith((" wakeOpen", "Done"))
    ]
    assert working_only == [], f"settling named places that ran only working: {working_only}"
    settling_only = [place for place in spans["whole-first-working"] if "onSettled" in place]
    assert settling_only == [], f"working named a place that ran only settling: {settling_only}"


def test_portions_split_a_span_at_where_the_work_was_done() -> None:
    cases = {
        (0, 10, 4): (4, 6),
        (0, 4, 4): (4, 0),
        (4, 6, 4): (0, 2),
        (5, 10, 4): (0, 5),
        (0, 3, None): (3, 0),
    }
    split = {span: portions(*span) for span in cases}
    assert split == cases, f"spans were split as {split}"


def test_a_kept_opening_is_said_kept_even_in_a_trace_begun_with_the_shell(
    tmp_path: Path,
) -> None:
    events: list[Event] = [
        ("Javascript", LAUNCHER, "toggled"),
        ("Javascript", LAUNCHER, "beginOpening"),
        ("Javascript", LAUNCHER, "openWorkDone"),
    ]
    trace = written(tmp_path, "kept.qtd", events, [(0, 4, 0), (0.5, 3, 1), (2, 1, 2)])
    _, said = settled(trace, fresh=True)
    assert [line.split(":", 1)[0] for line in said] == ["kept"], f"it was said as {said}"


def test_a_toggle_that_shut_the_launcher_is_no_opening(tmp_path: Path) -> None:
    trace = written(tmp_path, "shut.qtd", WHOLE_EVENTS[:1], [(0, 2, 0)])
    spans, said = settled(trace, fresh=True)
    assert (said, dict(spans)) == ([], {}), f"a shutting toggle was read as {said}, {spans}"


def test_only_a_trace_begun_with_the_shell_holds_its_first_opening(tmp_path: Path) -> None:
    trace = written(tmp_path, "whole.qtd", WHOLE_EVENTS, WHOLE_RANGES)
    root = ET.parse(trace).getroot()  # noqa: S314, the trace this test wrote
    hows = [one.how for one in openings(root, fresh=False)]
    assert hows == ["whole"], f"a trace begun later read its opening as {hows}"


def test_a_frames_wait_is_spanned_back_from_where_it_was_heard() -> None:
    opening = Opening(0, 10 * MS)
    opening.how, opening.done, opening.heard = "whole", 5 * MS, 20 * MS
    opening.line = "opening took 20 ms, (1 syncing, 3 before the shell heard it swapped)"
    windows, _ = windowed([opening])
    wanted = ("whole-unheard", 17 * MS, 20 * MS, None)
    assert windows[1] == wanted, f"its windows were {windows}"


def test_traces_merged_add_each_places_time_and_say_each_opening(tmp_path: Path) -> None:
    traces = [
        (written(tmp_path, name, WHOLE_EVENTS, WHOLE_RANGES), True) for name in ("a.qtd", "b.qtd")
    ]
    spans, said = gathered(traces, set())
    assert own(spans, "whole-first-working", "toggled") == pytest.approx(2 * TOGGLED_WORKING), (
        f"two traces' toggled added to {spans['whole-first-working']}"
    )
    assert counted(spans, "whole-first-working", "toggled") == len(traces), (
        f"two traces' toggled were counted {spans['whole-first-working']}"
    )
    names = [line.split(" ", 1)[0] for line in said]
    assert names == ["a.qtd", "b.qtd"], f"the openings were said as {said}"


def test_each_search_is_numbered_apart_across_traces(tmp_path: Path) -> None:
    traces = [
        (written(tmp_path, name, SEARCH_EVENTS, SEARCH_RANGES), False)
        for name in ("a.qtd", "b.qtd")
    ]
    spans, _ = gathered(traces, set())
    befores = sorted(span for span in spans if span.startswith("before#"))
    assert befores == ["before#1", "before#2"], f"two traces' searches were spanned {befores}"
    alone = profiled(traces[0][0], set(), 4)
    assert "before#5" in alone, f"a trace read after 4 searches spanned {sorted(alone)}"


def test_an_unreadable_trace_is_named_and_the_rest_are_read(tmp_path: Path) -> None:
    good = written(tmp_path, "good.qtd", WHOLE_EVENTS, WHOLE_RANGES)
    cut = tmp_path / "cut.qtd"
    cut.write_text(good.read_text()[:100])
    read, unread = readable([(cut, True), (good, True)])
    assert read == [(good, True)], f"of a cut trace and a whole one, {read} were read"
    assert [line.split(":", 1)[0] for line in unread] == ["cut.qtd"], f"it said {unread}"
