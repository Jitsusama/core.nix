"""Checks the copier check's reads of a copier are bounded and whole, with fake copiers.

copier-keeps-a-secret-in-memory.py reads what a copier said, how it ended and whether it
read its standard input, each for as long as its PATIENCE and no longer, so a copier that
holds on, or leaves a child holding its standard error open, fails a case rather than hanging
the check. Its own run needs a display, so these reads are pinned here with copiers that are
bash scripts: each ending one way, saying one thing, saying a line in pieces or half of one,
or never ending at all. PATIENCE is set to 2 s, so a read that waits past it plus a second
fails its case, and one that would hang is run on a thread of its own, so it fails rather
than hanging this test. A line is answered as the daemon hears it, exactly, and a half line
only once the copier closed its standard output, as the daemon reads whole lines and would
never hear one held open after. What a read took past its line is pinned too: it comes
first in how the copier ended, and a refusal keeps none of it. Long because every case
here pins one file's reads and kills with the same fake copiers and the one loaded check,
so a split would only part cases that change together when those reads do.

usage: copier-check-reads-bounded-test.py <bash> <copier-keeps-a-secret-in-memory.py>
"""

import contextlib
import importlib.util
import os
import select
import signal
import subprocess
import sys
import threading
import time
import traceback
import unittest
from typing import TYPE_CHECKING, override
from unittest import mock

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Iterator
    from types import ModuleType

    from _typeshed import OptExcInfo

# How long each read is given, in seconds, set on the copier check as its PATIENCE.
PATIENCE = 2.0
# How long past PATIENCE a bounded read may take to answer, in seconds.
SLACK = 1.0
# How long past PATIENCE and SLACK a read run on a thread of its own is waited on, in seconds,
# before its case fails as hung.
HUNG = 5.0
# The data fed to a reader, of a MiB, the copier's cap, so it outgrows a pipe's buffer.
DATA = b"x" * (1024 * 1024)
# The reads answered_in_time began, each on a thread of its own, in the order begun, so a
# fake copier's cleanup knows which of them may still be reading its pipes.
READS: list[threading.Thread] = []
# What each read's thread raised, by its thread, as heard raises it.
RAISED: dict[threading.Thread, BaseException] = {}
# Why a fake copier refused, for the refusals it's judged by.
WHY = "wl-copy: refused a sensitive copy: it is past 1 MiB"
# A fake copier that moves itself into this test's own group, the one group of its session
# sure to be there, says so, and holds on.
WANDERING = (
    "import os, time; os.setpgid(0, os.getpgid(os.getppid())); print('left', flush=True); "
    "time.sleep(30)"
)


def loaded(path: str) -> ModuleType:
    """Load the copier check from its file, its PATIENCE cut to this test's."""
    spec = importlib.util.spec_from_file_location("copier_check", path)
    if spec is None or spec.loader is None:
        why = f"{path} isn't a module Python can load"
        raise SystemExit(why)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    # A renamed PATIENCE would otherwise be set beside it, unread, and show only as slow cases.
    if not hasattr(module, "PATIENCE"):
        why = f"{path} has no PATIENCE to cut to this test's"
        raise SystemExit(why)
    # A module's type reads any name but sets none, so the patience is set in its namespace.
    vars(module)["PATIENCE"] = PATIENCE
    return module


BASH = sys.argv[1]
CHECK = loaded(sys.argv[2])


@contextlib.contextmanager
def copier(
    script: str, stdin: int | None = None, kept: tuple[int, ...] = ()
) -> Iterator[subprocess.Popen[bytes]]:
    """Start a fake copier running `script`, and kill it and whatever it left once done.

    It starts in a session of its own, so a child it left behind is killed with its group.
    Its standard input is `stdin` where given, so the test says what it reads and when, and
    the descriptors in `kept` stay open in it, under the same numbers.
    """
    begun = len(READS)
    started = subprocess.Popen(
        [BASH, "-c", script],
        stdin=stdin,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
        pass_fds=kept,
    )
    try:
        yield started
    finally:
        # Linux signals a group left with only its ended, unwaited leader without fault, as
        # a zombie still counts, but Darwin refuses with EPERM; ESRCH comes once none is left.
        with contextlib.suppress(ProcessLookupError, PermissionError):
            os.killpg(started.pid, signal.SIGKILL)
        started.wait()
        let_go(started, begun)


@contextlib.contextmanager
def wandering() -> Iterator[subprocess.Popen[bytes]]:
    """Start a fake copier that moves itself out of its own group, and kill it once done.

    It leads a group in this test's session, as the copier check starts a copier, since a
    session's leader can't move to another group. Outside its group, it's killed by its pid.
    """
    begun = len(READS)
    started = subprocess.Popen(
        [sys.executable, "-c", WANDERING],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        process_group=0,
    )
    try:
        yield started
    finally:
        started.kill()
        started.wait()
        let_go(started, begun)


def let_go(started: subprocess.Popen[bytes], begun: int) -> None:
    """Close a fake copier's pipes once each read begun since the `begun`th has ended.

    Each is waited on for PATIENCE and SLACK, as the copier's kill ends a read of it within
    that. A read still going then is left the pipes open, never closed, so their numbers
    can't be given to a later case's pipes for it to read in place of its own.
    """
    reads = READS[begun:]
    for reading in reads:
        reading.join(PATIENCE + SLACK)
    if any(reading.is_alive() for reading in reads):
        return
    for pipe in (started.stdout, started.stderr):
        if pipe is not None:
            pipe.close()


def all_ended(reading: int) -> bool:
    """Answer whether all that held a pipe's writing end has ended, given SLACK to.

    The pipe ends once every holder has, a zombie not waited for included, as it holds no
    descriptors, so this is never fooled by one, as a signal sent to a pid is.
    """
    if not select.select([reading], [], [], SLACK)[0]:
        return False
    return os.read(reading, 1) == b""


def timed[T](read: Callable[[], T]) -> tuple[T, float]:
    """Answer what `read` answers and how long it took, in seconds."""
    began = time.monotonic()
    answer = read()
    return answer, time.monotonic() - began


def answered_in_time[T](read: Callable[[], T]) -> tuple[T, float] | None:
    """Answer what `read` answers and how long it took, or None if it's still reading.

    It's read on a thread of its own, waited on for PATIENCE, SLACK and HUNG, so a read that
    hangs fails its case rather than this test; the thread is left to end with the copier,
    whose cleanup waits for it before letting go of its pipes. A read that raised fails its
    case saying what it raised, not that it hung, as threading.excepthook, set to heard, keeps
    what the thread raised; the thread stays a daemon, so a read that hangs still fails by
    time and never holds the test open.
    """
    answered: list[tuple[T, float]] = []
    reading = threading.Thread(target=lambda: answered.append(timed(read)), daemon=True)
    READS.append(reading)
    reading.start()
    reading.join(PATIENCE + SLACK + HUNG)
    raised = RAISED.pop(reading, None)
    if raised is not None:
        why = f"the read raised {raised!r} rather than answering"
        raise AssertionError(why) from raised
    return answered[0] if answered else None


def heard(raised: threading.ExceptHookArgs) -> None:
    """Keep what a read's thread raised, by its thread, for answered_in_time to fail by.

    It's set as threading.excepthook, which a thread calls with what it raised before it ends,
    so a join that saw the thread end sees what it raised too.
    """
    if raised.thread is not None and raised.exc_value is not None:
        RAISED[raised.thread] = raised.exc_value


def a_running_copier_has_not_refused() -> None:
    """refused_instead answers None for a copier still running."""
    with copier("exec sleep 30") as running:
        refused = CHECK.refused_instead(running)
    assert refused is None, f"a running copier was said to have refused: {refused!r}"


def a_failing_copier_is_refused_with_what_it_said() -> None:
    """refused_instead names how a copier ended and what it said on its standard error."""
    with copier("echo nope >&2; exit 3") as failing:
        failing.wait()
        refused = CHECK.refused_instead(failing)
    wanted = "it ended with 3, saying 'nope'"
    assert refused == wanted, f"a copier ending with 3 was said {refused!r}, not {wanted!r}"


def a_copier_ending_well_is_said_to_have_copied() -> None:
    """refused_instead says a copier ending with 0 ended as if it had copied."""
    with copier("exit 0") as ending_well:
        ending_well.wait()
        refused = CHECK.refused_instead(ending_well)
    wanted = "it ended with 0, as if it had copied, yet nothing pasted"
    assert refused == wanted, f"a copier ending with 0 was said {refused!r}, not {wanted!r}"


def a_child_holding_standard_error_open_is_waited_on_no_longer_than_patience() -> None:
    """refused_instead reads a copier whose child holds its standard error for PATIENCE alone.

    It still says how the copier ended and what it said before it ended.
    """
    with copier("(sleep 30 >&2 &) ; echo gone >&2; exit 4") as leaving:
        leaving.wait()
        refused, took = timed(lambda: CHECK.refused_instead(leaving))
    assert took < PATIENCE + SLACK, f"a child holding standard error open held it {took:.1f} s"
    wanted = f"it ended with 4, its standard error still open after {PATIENCE:g} s"
    assert refused is not None, "a copier that ended with 4 was said not to have refused"
    assert refused.startswith(wanted), f"it was said {refused!r}, not {wanted!r}"
    assert "gone" in refused, f"it was said {refused!r}, without what it said, 'gone'"


def a_copier_never_ending_is_ended_after_patience() -> None:
    """ended_within answers None for a copier that never ends, and kills it, within PATIENCE."""
    with copier("exec sleep 30") as holding:
        (code, _, _), took = timed(lambda: CHECK.ended_within(holding))
        assert code is None, f"a copier that never ends was said to end with {code}"
        assert took < PATIENCE + SLACK, f"a copier that never ends held it {took:.1f} s"
        assert holding.poll() is not None, "a copier that never ends was left running"


def a_copier_never_ending_is_ended_with_its_children_after_patience() -> None:
    """ended_within kills a copier that never ends with its group, and answers within PATIENCE.

    Its child holds its pipes open, so a read waiting for them to close once the copier
    alone was killed would wait for the child. The child alone holds a pipe of the test's
    too, whose end says it died, as a read that gave up on the pipes in time wouldn't.
    """
    reading, writing = os.pipe()
    script = f"sleep 30 & exec {writing}>&-; exec sleep 30"
    try:
        with copier(script, kept=(writing,)) as holding:
            os.close(writing)
            answer = answered_in_time(lambda: CHECK.ended_within(holding))
            died = all_ended(reading)
    finally:
        os.close(reading)
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a copier whose child holds its pipes held it past {waited:g} s"
    (code, _, _), took = answer
    assert code is None, f"a copier that never ends was said to end with {code}"
    assert died, "a copier's child in its group was left running once it was ended"
    assert took < PATIENCE + SLACK, f"a copier whose child holds its pipes held it {took:.1f} s"


def a_child_left_outside_the_copiers_group_is_waited_on_no_longer_than_patience() -> None:
    """ended_within gives up on pipes held past the copier's group after PATIENCE once more.

    The child is a job of its own, outside the group killed, so it holds the pipes open past
    it; ended_within still says what the copier said by then. The copier says the child's
    pid first, so the test sees it left the group, and kills it however the read went, so a
    read that hung leaves no child behind.
    """
    script = "set -m; sleep 20 & set +m; echo $!; echo gone >&2; exec sleep 30"
    with copier(script) as holding:
        child = int(CHECK.said_next(holding))
        try:
            left = os.getpgid(child) != holding.pid
            answer = answered_in_time(lambda: CHECK.ended_within(holding))
        finally:
            with contextlib.suppress(ProcessLookupError):
                os.kill(child, signal.SIGKILL)
    assert left, "a child meant to be outside the copier's group was in it"
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a child outside the copier's group held it past {waited:g} s"
    (code, said, _), took = answer
    assert code is None, f"a copier that never ends was said to end with {code}"
    assert took < 2 * PATIENCE + SLACK, f"a child outside its group held it {took:.1f} s"
    assert said == "gone\n", f"a copier saying 'gone' was said to say {said!r}"


def a_copier_leaving_its_own_group_is_killed_by_its_pid_within_patience() -> None:
    """ended_within kills a copier that moved out of its own group by its pid, within PATIENCE.

    Its group's kill misses it, so a check killing only the group, then waiting for it to
    end, would wait on it for good.
    """
    with wandering() as leaving:
        moved = CHECK.said_next(leaving)
        answer = answered_in_time(lambda: CHECK.ended_within(leaving))
        ran_on = leaving.poll() is None
    assert moved == "left", f"a copier moving out of its group said {moved!r}, not 'left'"
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a copier outside its own group held it past {waited:g} s"
    (code, _, _), took = answer
    assert code is None, f"a copier that never ends was said to end with {code}"
    assert took < PATIENCE + SLACK, f"a copier outside its own group held it {took:.1f} s"
    assert not ran_on, "a copier outside its own group was left running"


def a_waited_copiers_group_is_never_killed() -> None:
    """Check killed kills no group of a copier Popen waited for, as its pid may be reused.

    No pid can be made to be reused on cue, so every group signal is watched for instead.
    """
    signalled: list[int] = []

    def watched(group: int, _: int) -> None:
        signalled.append(group)

    with copier("exit 3") as ending:
        ending.wait()
        with mock.patch.object(os, "killpg", watched):
            CHECK.killed(ending)
    assert signalled == [], f"a copier waited for had its group {signalled} signalled"


def an_ended_copier_is_refused_once_its_group_is_killed() -> None:
    """refused_instead kills what a copier that ended left in its group, then says why.

    The copier ended unwaited, as the check sees one end, so its pid still names its group.
    Its child holds its standard error, so a read waiting for it to close would wait for the
    child, and alone holds a pipe of the test's too, whose end says it died.
    """
    reading, writing = os.pipe()
    script = f"sleep 30 & exec {writing}>&-; echo gone >&2; exit 3"
    try:
        with copier(script, kept=(writing,)) as ending:
            os.close(writing)
            unwaited(ending)
            refused, took = timed(lambda: CHECK.refused_instead(ending))
            died = all_ended(reading)
    finally:
        os.close(reading)
    assert died, "a child left in an ended copier's group ran on once it was refused"
    assert took < PATIENCE, f"a child left in an ended copier's group held it {took:.1f} s"
    wanted = "it ended with 3, saying 'gone'"
    assert refused == wanted, f"an ended copier was said {refused!r}, not {wanted!r}"


def a_copier_seen_to_end_is_killed_with_its_group() -> None:
    """Killed kills what a copier left in its group once ended saw it end, as cleanups do.

    ended leaves the copier unwaited, so killed still reaches its group by its pid. Its child
    alone holds a pipe of the test's, whose end says it died.
    """
    reading, writing = os.pipe()
    script = f"sleep 30 & exec {writing}>&-; exit 3"
    try:
        with copier(script, kept=(writing,)) as ending:
            os.close(writing)
            unwaited(ending)
            said = CHECK.ended(ending)
            CHECK.killed(ending)
            died = all_ended(reading)
    finally:
        os.close(reading)
    wanted = "it ended with 3 while it should hold the copy"
    assert said == wanted, f"an ended copier was said {said!r}, not {wanted!r}"
    assert died, "a child left in an ended copier's group ran on once it was killed"


def unwaited(started: subprocess.Popen[bytes]) -> None:
    """Wait until a fake copier has ended, leaving it unwaited, a zombie, as the check would.

    It waits without a bound, as each copier given it ends the moment its child has begun.
    """
    os.waitid(os.P_PID, started.pid, os.WEXITED | os.WNOWAIT)


def each_refusal_names_what_was_wrong() -> None:
    """Check refusal says a copier held on, ended well or said the wrong thing, alone.

    One that held on is said with what it said by then, as that's all there is to tell why.
    """
    held = CHECK.refusal(None, "", WHY)
    assert held == "it held the clipboard", f"a copier holding on was said {held!r}"
    saying = CHECK.refusal(None, "gone\n", WHY)
    wanted = "it held the clipboard, saying 'gone'"
    assert saying == wanted, f"a copier holding on saying 'gone' was said {saying!r}"
    copied = CHECK.refusal(0, "", WHY)
    assert copied == "it ended as if it had copied", f"one ending with 0 was said {copied!r}"
    other = CHECK.refusal(2, "other", WHY) or ""
    assert "other" in other, f"one saying 'other' was said {other!r}, without what it said"
    assert WHY in other, f"one saying 'other' was said {other!r}, without what it should say"
    refused = CHECK.refusal(2, WHY, WHY)
    assert refused is None, f"one refusing as it should was said {refused!r}"


def a_reader_never_reading_is_fed_no_longer_than_patience() -> None:
    """Check fed gives up on a reader that never reads within PATIENCE, saying what's left.

    It waits on the reader rather than trying to write over and over, so it spends under
    half of PATIENCE on the processor meanwhile.
    """
    reading, writing = os.pipe()
    try:
        spent = time.process_time()
        stalled, took = timed(lambda: CHECK.fed(writing, DATA))
        spent = time.process_time() - spent
    finally:
        os.close(reading)
    assert took < PATIENCE + SLACK, f"a reader that never reads held it {took:.1f} s"
    assert spent < PATIENCE / 2, f"it spent {spent:.1f} s on the processor feeding it"
    wanted = "it stopped reading with "
    assert stalled is not None, "a reader that never reads was said to read all of it"
    assert stalled.startswith(wanted), f"it was said {stalled!r}, not {wanted!r}"
    assert stalled.endswith(" bytes left"), f"it was said {stalled!r}, not what was left"
    left = int(stalled.removeprefix(wanted).removesuffix(" bytes left"))
    assert 0 < left < len(DATA), f"it was said {left} bytes were left, of {len(DATA)}"


def a_reader_that_closed_is_fed_without_fault() -> None:
    """Check fed answers None for a reader that closed its end, as it has read its last."""
    reading, writing = os.pipe()
    os.close(reading)
    stalled = CHECK.fed(writing, DATA)
    assert stalled is None, f"a reader that closed was said {stalled!r}"


def a_silent_copier_says_nothing_after_patience() -> None:
    """said_next answers nothing for a copier that says nothing, within PATIENCE."""
    with copier("exec sleep 30") as silent:
        said, took = timed(lambda: CHECK.said_next(silent))
    assert said == "", f"a copier saying nothing was said to say {said!r}"
    assert took < PATIENCE + SLACK, f"a copier saying nothing held it {took:.1f} s"


def a_copier_saying_half_a_line_is_answered_within_patience() -> None:
    """said_next answers a line a copier began and held on after as unfinished, in PATIENCE."""
    with copier("printf ready; exec sleep 600") as halfway:
        answer = answered_in_time(lambda: CHECK.said_next(halfway))
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a copier saying half a line held it past {waited:g} s"
    said, took = answer
    unfinished = f"ready {CHECK.UNFINISHED}"
    assert said == unfinished, (
        f"a copier saying 'ready' with no newline and holding on was said {said!r}, "
        f"not {unfinished!r}, though the daemon would never hear it"
    )
    assert took < PATIENCE + SLACK, f"a copier saying half a line held it {took:.1f} s"


def a_copier_ending_on_half_a_line_is_answered_it() -> None:
    """said_next answers a half line a copier ended on as said, as the daemon hears it."""
    with copier("printf ready") as ending:
        said, took = timed(lambda: CHECK.said_next(ending))
    assert said == "ready", f"a copier saying 'ready' with no newline and ending was {said!r}"
    assert took < SLACK, f"a copier ending on half a line held it {took:.1f} s"


def a_copier_saying_a_line_in_pieces_is_answered_what_came_in_patience() -> None:
    """said_next joins a line said in pieces, and stops at PATIENCE from its start.

    Each piece comes 1.5 s after the last, inside PATIENCE, and the newline only at 4.5 s,
    so a read bounded afresh by each piece would answer the whole line, and only one bounded
    from its start answers what came by then. How fast bash starts decides only how many of
    the first pieces that is.
    """
    script = "printf r; sleep 1.5; printf e; sleep 1.5; printf a; sleep 1.5; printf 'dy\\n'"
    with copier(f"{script}; exec sleep 30") as slow:
        answer = answered_in_time(lambda: CHECK.said_next(slow))
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a copier saying a line in pieces held it past {waited:g} s"
    said, took = answer
    came = [f"{begun} {CHECK.UNFINISHED}" for begun in ("r", "re")]
    assert said in came, (
        f"a copier saying 'r', then 'e', 'a' and 'dy' 1.5 s apart was said {said!r}, "
        f"not one of {came!r}, what it said by the patience"
    )
    assert took < PATIENCE + SLACK, f"a copier saying a line in pieces held it {took:.1f} s"


def a_half_line_held_at_the_patience_is_finished_by_the_next_read() -> None:
    """said_next keeps a half line it answered as unfinished, and the next read finishes it.

    The copier says the rest only once the test tells it to, after the first read has
    answered, so how long anything takes decides nothing.
    """
    reading, writing = os.pipe()
    with copier("printf rea; read -r _; printf 'dy\\n'; exec sleep 30", stdin=reading) as slow:
        os.close(reading)
        first = CHECK.said_next(slow)
        os.write(writing, b"\n")
        os.close(writing)
        second = CHECK.said_next(slow)
    unfinished = f"rea {CHECK.UNFINISHED}"
    assert first == unfinished, f"'rea' held past the patience was said {first!r}"
    assert second == "ready", f"'rea' then 'dy' was next said {second!r}, not 'ready'"


def a_line_is_answered_as_the_daemon_hears_it_exactly() -> None:
    """said_next takes off a line's newline and a carriage return before it, and nothing else."""
    with copier("printf 'ready \\n held\\nready\\r\\n'") as saying:
        saying.wait()
        spaced = CHECK.said_next(saying)
        led = CHECK.said_next(saying)
        returned = CHECK.said_next(saying)
    assert spaced == "ready ", f"'ready ', which the daemon refuses, was said {spaced!r}"
    assert led == " held", f"' held', which the daemon refuses, was said {led!r}"
    assert returned == "ready", f"'ready' ended by a carriage return was said {returned!r}"


def a_carriage_return_ending_a_copier_with_no_newline_is_kept() -> None:
    """said_next keeps a final carriage return that no newline follows, as the daemon does.

    lines() takes one off only before a newline, so a copier ending on 'ready' and a carriage
    return is never heard as 'ready'.
    """
    with copier("printf 'ready\\r'") as ending:
        ending.wait()
        said = CHECK.said_next(ending)
    assert said == "ready\r", f"'ready\\r' said with no newline and ending was said {said!r}"


def a_copier_pouring_out_one_line_is_answered_at_the_cap() -> None:
    """said_next answers a copier pouring out bytes with no newline once SAID_CAP has come.

    It pours a MiB, far past the cap, and holds on without ending, so a read that ignored
    the cap would hold no more than that, and fail on how long its answer is and took, and
    on its thread, so one that never answered fails too, rather than reading on for PATIENCE
    at whatever pace the machine pours.
    """
    pour = f"head -c {len(DATA)} /dev/zero | tr '\\0' x; exec sleep 30"
    with copier(pour) as pouring:
        answer = answered_in_time(lambda: CHECK.said_next(pouring))
    waited = PATIENCE + SLACK + HUNG
    assert answer is not None, f"a copier pouring out a line held it past {waited:g} s"
    said, took = answer
    assert said.endswith(CHECK.UNFINISHED), f"a line with no end was said {said[:80]!r}"
    most = CHECK.SAID_CAP + len(CHECK.UNFINISHED) + 1
    assert len(said) <= most, f"a line with no end was answered {len(said)} characters long"
    assert took < SLACK, f"a copier pouring out a line held it {took:.1f} s"


def said_at_once(said: bytes) -> int:
    """Answer a pipe's reading end with `said` written to it whole and closed, for cat to say.

    A fake copier running cat on it says it in one write, so a read of the copier gets all of
    it or none of it, however fast bash starts.
    """
    reading, writing = os.pipe()
    os.write(writing, said)
    os.close(writing)
    return reading


def a_line_is_cut_at_the_cap_never_past_it() -> None:
    """said_next answers no more of a line than SAID_CAP, even after what it kept of a read.

    The copier says 'ready' and twice the cap with no newline at once, so the first read
    keeps what came past 'ready', and the second may read only what the cap leaves.
    """
    told = said_at_once(b"ready\n" + b"x" * (2 * CHECK.SAID_CAP))
    with copier("cat; exec sleep 30", stdin=told) as pouring:
        os.close(told)
        first = CHECK.said_next(pouring)
        second = CHECK.said_next(pouring)
    assert first == "ready", f"a copier saying 'ready' then more was first said {first!r}"
    cut = f"{'x' * CHECK.SAID_CAP} {CHECK.UNFINISHED}"
    assert second == cut, (
        f"a line past the cap was answered {len(second)} characters long, "
        f"not {len(cut)}: the cap's worth and {CHECK.UNFINISHED!r}"
    )


def a_line_cut_at_the_cap_is_read_on_and_never_ready() -> None:
    """said_next reads on past a line it cut at SAID_CAP, and answers its end unfinished.

    The daemon hears the whole line, the cap's worth and 'ready', so its end is never 'ready'.
    """
    told = said_at_once(b"x" * CHECK.SAID_CAP + b"ready\n")
    with copier("cat; exec sleep 30", stdin=told) as pouring:
        os.close(told)
        first = CHECK.said_next(pouring)
        second, took = timed(lambda: CHECK.said_next(pouring))
    cut = f"{'x' * CHECK.SAID_CAP} {CHECK.UNFINISHED}"
    assert first == cut, f"a line past the cap was first said {first[-80:]!r}, not cut at it"
    ended = f"ready {CHECK.UNFINISHED}"
    assert second == ended, f"the end of a line past the cap was said {second[-80:]!r}"
    assert took < SLACK, f"the end of a line past the cap took {took:.1f} s to answer"


def a_line_after_one_cut_at_the_cap_is_answered_whole() -> None:
    """said_next answers the line after one it cut at SAID_CAP whole, once that one has ended.

    The copier says the cap's worth, the rest of that line and the next at once, so the
    second read ends the cut line and keeps the next, and the third answers it as said: from
    what was kept, as the copier says nothing more, and no longer cut, as it's a line of its
    own.
    """
    told = said_at_once(b"x" * CHECK.SAID_CAP + b"rest\nready\n")
    with copier("cat; exec sleep 30", stdin=told) as pouring:
        os.close(told)
        first = CHECK.said_next(pouring)
        second = CHECK.said_next(pouring)
        third, took = timed(lambda: CHECK.said_next(pouring))
    cut = f"{'x' * CHECK.SAID_CAP} {CHECK.UNFINISHED}"
    assert first == cut, f"a line past the cap was first said {first[-80:]!r}, not cut at it"
    rest = f"rest {CHECK.UNFINISHED}"
    assert second == rest, f"the end of a line past the cap was said {second[-80:]!r}"
    assert third == "ready", f"the line after one cut at the cap was said {third[-80:]!r}"
    assert took < SLACK, f"the line after one cut at the cap took {took:.1f} s to answer"


def a_copier_saying_two_lines_at_once_is_answered_each_in_turn() -> None:
    """said_next answers two lines a copier said at once one at a time, the first first.

    The copier has ended before the first read, so both lines are there to come in it, and
    the second can be answered only from what the first read kept.
    """
    with copier("printf 'ready\\nheld\\n'") as saying:
        saying.wait()
        first = CHECK.said_next(saying)
        second, took = timed(lambda: CHECK.said_next(saying))
    assert first == "ready", f"a copier saying 'ready' then 'held' was first said {first!r}"
    assert second == "held", f"a copier saying 'ready' then 'held' was next said {second!r}"
    assert took < SLACK, f"the second line, said with the first, took {took:.1f} s to answer"


def a_copier_with_no_pipe_to_read_raises_as_the_checks_own_fault() -> None:
    """said_next raises for a copier whose standard output it has no pipe to, not answer "".

    No pipe is the check's own wiring, not anything the copier did, so it isn't answered as
    a copier that said nothing, nor failed as one that refused.
    """
    unpiped = subprocess.Popen([BASH, "-c", "echo ready"], stdout=subprocess.DEVNULL)
    try:
        said = CHECK.said_next(unpiped)
    except ValueError:
        return
    finally:
        unpiped.wait()
    why = f"a copier with no pipe for its standard output was said {said!r}, not raised"
    raise AssertionError(why)


def a_read_that_raised_fails_saying_so() -> None:
    """answered_in_time fails a read that raised by what it raised, not as one that hung."""

    def raising() -> None:
        why = "no pipe"
        raise ValueError(why)

    failed = ""
    try:
        answer = answered_in_time(raising)
    except AssertionError as wrong:
        failed = str(wrong)
    else:
        why = f"a read that raised was answered {answer!r}, as if it hung or answered"
        raise AssertionError(why)
    assert "ValueError('no pipe')" in failed, f"a read that raised failed as {failed!r}"


def a_case_that_raised_fails_by_what_it_raised_and_the_run_goes_on() -> None:
    """Check a case that raised, as one calling said_next may, fails by what it raised.

    Its failure says where it raised, and the case after it still runs, by its own name.
    """

    def raising() -> None:
        why = "no pipe"
        raise ValueError(why)

    def holding() -> None:
        """Hold, as a case after one that raised should be let to."""

    told = list(outcomes([raising, holding]))
    names = [name for name, _ in told]
    assert names == ["raising", "holding"], f"a run of a case that raised, then one, ran {names}"
    (_, raised), (_, held) = told
    wanted = "it raised ValueError('no pipe')"
    assert raised is not None, "a case that raised was said to hold"
    assert raised.startswith(wanted), f"a case that raised failed as {raised!r}, not {wanted!r}"
    assert "in raising" in raised, f"a case that raised failed as {raised!r}, not where it did"
    assert held is None, f"the case after one that raised failed as {held!r}"


def what_said_next_read_past_its_line_is_kept_for_how_the_copier_ended() -> None:
    """ended_within's standard output begins with what said_next read but didn't answer.

    So nothing a copier said after the line answered is lost, or kept once it has ended.
    """
    with copier("printf 'ready\\nheld\\nmore\\n'") as saying:
        saying.wait()
        first = CHECK.said_next(saying)
        code, _, told = CHECK.ended_within(saying)
        kept = saying in CHECK.UNANSWERED
    assert first == "ready", f"a copier saying 'ready' then more was first said {first!r}"
    assert code == 0, f"a copier that ended with 0 was said to end with {code}"
    wanted = "held\nmore\n"
    assert told == wanted, f"after 'ready', it was said to say {told!r}, not {wanted!r}"
    assert not kept, "what it said past 'ready' was still kept once it had ended"


def what_said_next_read_past_its_line_is_dropped_for_a_refusal() -> None:
    """refused_instead keeps nothing said_next read of a copier, which may hold its secret."""
    with copier("printf 'ready\\nheld\\nmore\\n'; exit 5") as saying:
        saying.wait()
        CHECK.said_next(saying)
        refused = CHECK.refused_instead(saying)
        kept = saying in CHECK.UNANSWERED
    wanted = "it ended with 5, saying ''"
    assert refused == wanted, f"a copier ending with 5 was said {refused!r}, not {wanted!r}"
    assert not kept, "what it said past 'ready' was still kept after it was said to refuse"


CASES = [
    a_running_copier_has_not_refused,
    a_failing_copier_is_refused_with_what_it_said,
    a_copier_ending_well_is_said_to_have_copied,
    a_child_holding_standard_error_open_is_waited_on_no_longer_than_patience,
    a_copier_never_ending_is_ended_after_patience,
    a_copier_never_ending_is_ended_with_its_children_after_patience,
    a_child_left_outside_the_copiers_group_is_waited_on_no_longer_than_patience,
    a_copier_leaving_its_own_group_is_killed_by_its_pid_within_patience,
    a_waited_copiers_group_is_never_killed,
    each_refusal_names_what_was_wrong,
    a_reader_never_reading_is_fed_no_longer_than_patience,
    a_reader_that_closed_is_fed_without_fault,
    a_silent_copier_says_nothing_after_patience,
    a_copier_saying_half_a_line_is_answered_within_patience,
    a_copier_ending_on_half_a_line_is_answered_it,
    a_copier_saying_a_line_in_pieces_is_answered_what_came_in_patience,
    a_copier_saying_two_lines_at_once_is_answered_each_in_turn,
    a_half_line_held_at_the_patience_is_finished_by_the_next_read,
    a_line_is_answered_as_the_daemon_hears_it_exactly,
    a_carriage_return_ending_a_copier_with_no_newline_is_kept,
    a_copier_pouring_out_one_line_is_answered_at_the_cap,
    a_line_is_cut_at_the_cap_never_past_it,
    a_line_cut_at_the_cap_is_read_on_and_never_ready,
    a_line_after_one_cut_at_the_cap_is_answered_whole,
    a_copier_with_no_pipe_to_read_raises_as_the_checks_own_fault,
    a_read_that_raised_fails_saying_so,
    a_case_that_raised_fails_by_what_it_raised_and_the_run_goes_on,
    what_said_next_read_past_its_line_is_kept_for_how_the_copier_ended,
    what_said_next_read_past_its_line_is_dropped_for_a_refusal,
]
# A copier is seen to end unwaited only through waitid, which Darwin's Python lacks before
# 3.14, so there these two can't be made, and the check polls instead, as exited says.
if hasattr(os, "waitid"):
    CASES += [
        an_ended_copier_is_refused_once_its_group_is_killed,
        a_copier_seen_to_end_is_killed_with_its_group,
    ]


class Heard(unittest.TestResult):
    """unittest's account of a case it ran, keeping what the case raised as it raised it."""

    def __init__(self) -> None:
        """Begin with nothing raised."""
        super().__init__()
        self.raised: BaseException | None = None

    @override
    def addFailure(self, test: unittest.TestCase, err: OptExcInfo) -> None:
        """Keep the assertion that failed, as unittest's account does its traceback."""
        super().addFailure(test, err)
        self.raised = err[1]

    @override
    def addError(self, test: unittest.TestCase, err: OptExcInfo) -> None:
        """Keep what else the case raised, as unittest's account does its traceback."""
        super().addError(test, err)
        self.raised = err[1]


def failure(case: Callable[[], None]) -> str | None:
    """Run `case`, answering how it failed, or None if it held.

    unittest runs it, so whatever it raised is its failure and never this test's: one that
    raised fails saying what it raised, as answered_in_time fails a read, so one calling
    said_next itself fails by its name and the cases after it still run. Its traceback
    follows, as does that of what a failed assertion was raised from, so where it raised is
    found; a failed assertion alone says what was wrong itself.
    """
    account = Heard()
    unittest.FunctionTestCase(case).run(account)
    wrong = account.raised
    if wrong is None:
        return None
    if isinstance(wrong, AssertionError):
        return str(wrong) + traced(wrong.__cause__)
    return f"it raised {wrong!r}" + traced(wrong)


def traced(raised: BaseException | None) -> str:
    """Answer the traceback of what was `raised`, after a newline, or nothing for None."""
    if raised is None:
        return ""
    return "\n" + "".join(traceback.format_exception(raised)).rstrip()


def outcomes(cases: Iterable[Callable[[], None]]) -> Iterator[tuple[str, str | None]]:
    """Run each case in turn, answering its name and how it failed, or None if it held."""
    for case in cases:
        yield case.__name__, failure(case)


def main() -> None:
    """Run every case, and fail naming each that didn't hold."""
    threading.excepthook = heard
    failed: list[str] = []
    for name, wrong in outcomes(CASES):
        if wrong is None:
            print(f"{name}: held")
        else:
            failed.append(name)
            print(f"{name}: {wrong}", file=sys.stderr)
    if failed:
        print(f"failed: {', '.join(failed)}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
