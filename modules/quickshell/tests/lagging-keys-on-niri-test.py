"""What the launcher's journal says of a lagging key while reports are off, on niri.

modules/quickshell/checks/core.nix runs this through pytest inside tests/lib/nested-niri.sh, with
the shell's reports off. A key slower to its frame than launcher/Trials.js's FELT_MS is said in the
journal by what it was (Presented.timedShown): words typed by how many letters, a step by its
arrow and the key of the launcher's own place or program it took, else the letters of the row it
named, and a key the launcher names itself, an arrow or a jump, whole, since nobody wrote it. Each
of Launcher.qml's callers of keyTimed says which its key is, which no case in Qt's engine reaches,
so these press each kind and read its line. A key listed without a daemon's answer, and the
answer that comes late, count its letters the same way, and a lagging program's drawer is said by
its desktop entry's id (Presented.rowShown), never the name its window shows, so each program's
drawer is timed apart.
"""

from __future__ import annotations

import itertools
import re
import time
from typing import TYPE_CHECKING

import launcher_on_niri

if TYPE_CHECKING:
    from collections.abc import Callable

    from launcher_on_niri import Json, Shell

# How many times a kind of key is pressed for one of them to be slow enough to be said: the
# nested niri's software frames take longer than FELT_MS for nearly every key.
TRIES = 6
# How many openings an arrow is pressed in for down and up to be said: six that end on each.
ARROW_TRIES = 2 * TRIES
# How long a key's line has to reach the shell's log after its frame, in seconds.
WRITTEN_WITHIN = 2.0
# A lagging key's line, holding what it said of the key.
TOOK = re.compile(r"launcher: (.+?) took \d+ ms to its frame")
# An arrow as its line says it whole, quoted as Presented.typedShown quotes.
ARROWS = {'"\u2193"', '"\u2191"'}
# A jump back, a jump forward and the last place's key as their lines say them whole, by their
# keys as the table writes them, a sequence's a space apart.
WAYS = {'"Ctrl+o"', '"Ctrl+i"', '"Space Tab"'}
# Programs' and Network's own keys, which a step into either says, so each place is timed apart.
PROGRAMS = "collection:applications"
NETWORK = "category:network"
# How a step in and a step out begin.
STEPS = {"\u2192 ", "\u2190 "}
# What a key listed without an answer, and the answer late, say of the key's words.
LISTED = re.compile(r"launcher: (.+?) listed without ")
LATE = re.compile(r"launcher: .+? answered (.+?) \d+ ms after its key")
# Words typed with nothing else named by them, so no line says them but by the letters.
UNNAMED = "zygodactyl"
# What a program's drawer line says of its row, keyed `program:<its desktop entry's id>`: the id,
# shaped as an app's (KeysSaid.js's appWord), so RTOIMQ can time Chrome's drawer apart from
# kitty's (2026-11-24), and never more of the key.
PROGRAMS_DRAWER = re.compile(r'drawer for "program:([A-Za-z0-9][A-Za-z0-9.-]*)"')
# Any program's drawer line, shaped as PROGRAMS_DRAWER or said by its kind alone, but not one of
# another kind that begins with program's word.
A_PROGRAMS_DRAWER = re.compile(r'drawer for "program[:"]')
# How many of the launcher's newest lines a case that fails gives, since the check prints only
# the shell log's tail, which a later case's lines fill (#6855's merge run, 2026-11-26).
LINES_GIVEN = 30

# The shell, started once for the file's cases.
shell = launcher_on_niri.shell
# The launcher closed after each case, so one failing with it open, or still opening, fails alone.
launcher_closed_after = launcher_on_niri.launcher_closed_after


def keys_said(shell: Shell, mark: int) -> list[str]:
    """Give what each lagging key's line since the mark said of its key, oldest first."""
    return [found.group(1) for found in TOOK.finditer(launcher_on_niri.logged_since(shell, mark))]


def said_by(
    shell: Shell,
    press: Callable[[], None],
    enough: Callable[[list[str]], bool],
    tries: int = TRIES,
) -> list[str]:
    """Press as `press` does, `tries` times at most, until the keys said are `enough`.

    Give every key said since the first press, which a case reads whole, so a key said wrongly
    fails it whichever try said it.
    """
    mark = shell.mark()
    said: list[str] = []
    for _ in range(tries):
        press()
        deadline = time.monotonic() + WRITTEN_WITHIN
        while time.monotonic() < deadline:
            said = keys_said(shell, mark)
            if enough(said):
                return said
            time.sleep(launcher_on_niri.POLL)
    return said


def where(shell: Shell) -> tuple[object, object, object]:
    """Give the place the launcher has selected, its row's name, and how many it lists in all.

    The count takes in any headings, which nearly no list has. A launcher that can't be read,
    its read in the shell having thrown or answered nothing, fails the case as ShowingError,
    whose wrapping still says what each try before it saw, never pressed past as a try missed.
    """
    shown = shell.showing()
    return shown.get("current"), (shown.get("selected") or {}).get("name"), shown.get("count")


def test_down_and_up_are_each_said_whole(shell: Shell) -> None:
    """Down and up are each said as themselves, since the launcher names them and nobody typed.

    Only a key slower to its frame than FELT_MS is said, and a launcher done opening drew
    every arrow sooner: pressed in one opening once its rows were in, twelve arrows each moved
    the selection and none was said (2026-11-26). So each try opens the launcher, presses as
    soon as it's ready, while its opening still draws, and closes it, as the step cases do. A
    frame says only its newest key, so a try ends on the arrow it's for: down and up, then down,
    up and down, from the first row the opening selects. No try is for its first key: wtype's
    keys come with no press time (key-times/keytimes.cpp), so the launcher times them from when
    their handler runs, and a first key heard late after the opening can stay under the felt
    line and go unsaid (2026-11-27). core.nix#7087 times a key niri stamps from its press, but
    none of this case's is stamped. A failure, whether the arrows went unsaid or a try's wait ran
    out, gives where the selection stood after each try's arrows, and the launcher's own lines;
    launcher_closed_after then closes the launcher, so the next case fails only for its own.
    """
    seen: list[tuple[object, object, object]] = []
    tries = itertools.count()
    mark = shell.mark()

    def an_opening() -> None:
        keys = ["down", "up"] if next(tries) % 2 == 0 else ["down", "up", "down"]
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        for key in keys:
            shell.send_key(key)
        seen.append(where(shell))
        shell.close_launcher()

    def what_it_saw() -> str:
        logged = launcher_on_niri.logged_since(shell, mark).splitlines()
        lines = "\n".join([line for line in logged if "launcher: " in line][-LINES_GIVEN:])
        return f"place, row and count after each try's arrows: {seen}\n{lines}"

    try:
        said = said_by(shell, an_opening, lambda keys: set(keys) >= ARROWS, ARROW_TRIES)
    except (AssertionError, launcher_on_niri.ShowingError) as failed:
        message = f"{failed}\n{what_it_saw()}"
        raise type(failed)(message) from failed
    assert set(said) >= ARROWS, f"an arrow went unsaid as itself: {said}\n{what_it_saw()}"
    assert "1 letter" not in said, f"an arrow was counted as typed: {said}"
    # How many openings both took, which a run read with -s shows, so up's margin of its six
    # can be judged.
    print(f"down and up were said within {len(seen)} of {ARROW_TRIES} openings")


def test_a_step_in_and_out_says_its_arrow_and_the_places_key(shell: Shell) -> None:
    """Return into Programs and - out of it say their arrow and the place's own key.

    Either said as typed would count the arrow among the letters, and said by its name would say
    what a source may have written; the key is the launcher's own.
    """

    def in_and_out() -> None:
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.type_in("programs", selecting="Programs")
        shell.step_in()
        shell.normal()
        shell.send_chars("-")
        shell.launcher_until(lambda shown: not shown["held"])
        shell.close_launcher()

    said = said_by(shell, in_and_out, lambda keys: {key[:2] for key in keys} >= STEPS)
    steps = [key for key in said if key[:2] in STEPS]
    assert {key[:2] for key in steps} == STEPS, f"a step wasn't said: {said}"
    assert all(key[2:] == PROGRAMS for key in steps), f"a step said more than its key: {said}"
    assert not any("rograms" in key for key in said), f"a key said the row's name: {said}"


def test_a_way_back_is_said_by_its_key_whichever_way_it_is_timed(shell: Shell) -> None:
    """Ctrl+O, Ctrl+I and Space Tab are each said as themselves, never as letters typed.

    A way back puts back the words typed where it lands, and the field's change was the only
    key timed for it: Ctrl+O back to a home with eight letters typed was said as eight
    letters, and one that left the words as they were by no line (Launcher.qml's wayKey).
    Each of the launcher's two timings is pressed. Ctrl+O changes the field's words, so it is
    timed as that change. With home's words erased, Ctrl+I into Programs and Space Tab back
    leave them as they are, so each is timed where it lands. A way's name said more often than
    it was pressed would be another key said under it, as a letter typed after one.
    """
    pressed = itertools.count(1)

    def back_and_forward() -> None:
        next(pressed)
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.type_in("programs", selecting="Programs")
        shell.step_in()
        shell.normal()
        shell.send_key("ctrl-o")
        shell.launcher_until(lambda shown: not shown["held"] and shown["typed"] == "programs")
        shell.on_find()
        for _ in "programs":
            shell.send_key("backspace")
        shell.launcher_until(lambda shown: shown["typed"] == "")
        shell.normal()
        shell.send_key("ctrl-i")
        shell.launcher_until(lambda shown: bool(shown["held"]))
        shell.send_key("spc")
        shell.send_key("tab")
        shell.launcher_until(lambda shown: not shown["held"])
        shell.close_launcher()

    said = said_by(shell, back_and_forward, lambda keys: set(keys) >= WAYS)
    assert set(said) >= WAYS, f"a way back went unsaid as itself: {said}"
    tries = next(pressed) - 1
    often = {way: said.count(way) for way in sorted(WAYS)}
    assert max(often.values()) <= tries, f"a way's name was said for another key: {often}"


def test_a_word_and_a_space_says_the_step_it_took(shell: Shell) -> None:
    """A word and a space that step into a place say the step by its key, as Return's does.

    The space's key is timed as the step it took rather than as the letters typed.
    """

    def stepped_in() -> None:
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        shell.send_chars("network ")
        shell.launcher_until(lambda shown: shown["path"][-1:] == ["Network"])
        shell.close_launcher()

    said = said_by(shell, stepped_in, lambda keys: any(key[:2] == "\u2192 " for key in keys))
    steps = [key for key in said if key.startswith("\u2192 ")]
    assert steps, f"the step a space took wasn't said: {said}"
    assert all(key[2:] == NETWORK for key in steps), f"the step said more than its key: {said}"
    # The step's own key holds the word typed, so only the other lines are read for it.
    others = [key for key in said if key not in steps]
    assert not any("etwork" in key for key in others), f"a key said the row's name: {said}"


def logged_until(shell: Shell, mark: int, wanted: re.Pattern[str]) -> list[str]:
    """Give what each line since the mark matching `wanted` says, waiting until one does."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while time.monotonic() < deadline:
        logged = launcher_on_niri.logged_since(shell, mark)
        said = [found.group(1) for found in wanted.finditer(logged)]
        if said:
            return said
        time.sleep(launcher_on_niri.POLL)
    failed = f"no line said {wanted.pattern}:\n{shell.tail()}"
    raise AssertionError(failed)


def test_a_key_listed_without_an_answer_and_the_late_answer_count_its_letters(
    shell: Shell,
) -> None:
    """A key listed without the notices' answer, and their answer late, count what was typed.

    Said as typed, either would write the words, which may be a name or a password's.
    """
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    mark = shell.mark()
    with launcher_on_niri.notices_stopped():
        shell.type_in(UNNAMED)
        listed = logged_until(shell, mark, LISTED)
    late = logged_until(shell, mark, LATE)
    shell.close_launcher()
    keys = listed + late
    assert all(re.fullmatch(r"\d+ letters?", key) for key in keys), f"words were said: {keys}"


def program_timed_since(shown: Json, before: int) -> bool:
    """Say whether a program's drawer is the one timed since the launcher had timed `before`."""
    timed = shown["drawer"]["timed"]
    return timed["count"] > before and str(timed["key"]).startswith("program:")


def test_a_programs_lagging_drawer_is_said_by_its_id(shell: Shell) -> None:
    """A program's drawer lagging to its frame is said by its desktop entry's id, and no more.

    Launcher.qml's drawerMade hands Trials.drawerTimed the row as Presented.rowShown says it,
    which keeps a program's id as it keeps a window's app, so each program's drawer is timed
    apart, and drops any part past it; said by its kind alone, the line names the program the
    launcher timed nowhere.
    """
    keyed: set[str] = set()

    def drawn() -> None:
        shell.as_account(shell.ipc("toggle"))
        shell.launcher_ready()
        before = shell.showing()["drawer"]["timed"]["count"]
        shell.type_in("programs", selecting="Programs")
        shell.step_in()
        shell.launcher_until(lambda shown: program_timed_since(shown, before))
        keyed.add(str(shell.showing()["drawer"]["timed"]["key"]))
        shell.close_launcher()

    said = said_by(shell, drawn, lambda keys: any(PROGRAMS_DRAWER.fullmatch(key) for key in keys))
    programs = [key for key in said if A_PROGRAMS_DRAWER.match(key)]
    assert programs, f"no program's drawer was said: {said}"
    unshaped = [key for key in programs if not PROGRAMS_DRAWER.fullmatch(key)]
    assert not unshaped, f"a program's drawer was said without its id, or with more: {unshaped}"
    timed = {f'drawer for "{key}"' for key in keyed}
    assert timed & set(programs), f"no drawer said the program timed, {sorted(keyed)}: {programs}"


def test_a_shell_that_doesnt_report_refuses_to_say_every_arrows_move(shell: Shell) -> None:
    """Asked to say every arrow's move, a shell whose reports are off refuses and says so.

    The ask is a case's, to read the launcher's own sentence without a move made slow
    (launcher-on-niri-test.py). Taken by a shell that doesn't report, as Joel's, it would
    walk the sources a second time on every arrow until the shell restarted.
    """
    answered = shell.as_account(shell.ipc("arrowsSayEachMove", "true")).strip()
    assert answered == "refused", f"a shell with reports off took the ask: {answered}"


def test_a_shell_that_doesnt_report_refuses_to_hold_rows_run_once_its_gone(shell: Shell) -> None:
    """Asked to hold the rows run once the launcher is gone, a shell with reports off refuses.

    The ask is a case's, to lay what happens between a row's asking and its run without
    judging a time (agents-on-niri-test.py). Taken by a shell that doesn't report, as Joel's,
    it would keep every row that waits for the launcher to be gone from running until the
    shell restarted, with no sign. Its journal says it refused.
    """
    mark = shell.mark()
    try:
        answered = shell.as_account(shell.ipc("holdGone", "true")).strip()
        assert answered == "refused", f"a shell with reports off took the ask: {answered}"
    finally:
        # Let go whatever came of it: taken wrongly, the hold stood for every case after.
        shell.as_account(shell.ipc("holdGone", "false"))
    # Waited for, since the shell's log may reach its file a moment after the call answers.
    logged_until(shell, mark, re.compile(r"(launcher: holdGone refused)"))


def test_a_shell_that_doesnt_report_refuses_to_hold_a_fills_find(shell: Shell) -> None:
    """Asked to hold the slice that finds what a fill left, a shell with reports off refuses.

    The ask is a case's, to meet that slice with a key, a share or a walk at no builder's pace
    (opening-on-niri-test.py). Taken by a shell that doesn't report, as Joel's, every kept
    opening would stand as its chord drew it, unsearched and its sources asleep, until a key
    was pressed in it, and so until the shell restarted, with no sign. Its journal says it
    refused.
    """
    mark = shell.mark()
    try:
        answered = shell.as_account(shell.ipc("holdFind", "true")).strip()
        assert answered == "refused", f"a shell with reports off took the ask: {answered}"
    finally:
        # Let go whatever came of it: taken wrongly, the hold stood for every case after.
        shell.as_account(shell.ipc("holdFind", "false"))
    logged_until(shell, mark, re.compile(r"(launcher: holdFind refused)"))


def test_a_shell_that_doesnt_report_refuses_to_move_a_places_making(shell: Shell) -> None:
    """Asked for another bound on a place still being made, a shell with reports off refuses.

    The ask is a case's, so none hangs on how soon a builder heard a change
    (launcher_on_niri.py's launch, agents-on-niri-test.py). Taken by a shell that doesn't
    report, as Joel's, it would hold Agents' rows still, or reorder them late, until the shell
    restarted.
    """
    assert shell.making_shipped == "refused", f"the harness was answered {shell.making_shipped}"
    answered = shell.as_account(shell.ipc("makingWithin", "600000")).strip()
    assert answered == "refused", f"a shell with reports off took the ask: {answered}"


def test_a_shell_that_doesnt_report_refuses_to_hold_agents_wrapping_quiet(shell: Shell) -> None:
    """Asked to hold open the quiet Agents' wrapping gives a key, a shell with reports off refuses.

    The ask is a case's, to read a run giving way to a key without judging a time
    (agents-on-niri-test.py). Taken by a shell that doesn't report, as Joel's, it would leave
    an opening's rows at home unwrapped until the shell restarted. Its journal says it refused.
    """
    hold = f"qs -p {shell.folder} ipc call agents wrapQuietFor 3600000"
    mark = shell.mark()
    answered = shell.as_account(hold).strip()
    assert answered == "refused", f"a shell with reports off took the ask: {answered}"
    # Waited for, since the shell's log may reach its file a moment after the call answers.
    logged_until(shell, mark, re.compile(r"(agents wrapQuietFor refused)"))


def test_a_shell_that_doesnt_report_says_nothing_it_kept_of_what_he_did(shell: Shell) -> None:
    """A shell with reports off says no words searched, no row it made and no step he took.

    Asked how a source's search stands it refuses, and its head says none of the place held:
    the ask is a case's, to say why a place's rows never came (launcher-on-niri-test.py), and
    Programs, Code, Taken and Tabs hold the words last searched past the launcher's shut. Asked
    what its sources made it counts their rows and names none, where a case reads which rows a
    count past its bar was (launcher_on_niri.py's made_lately), a search's answer among them.
    Asked for its traces it gives none, where a case reads each step's and act's row by key
    (Traces.qml). Said by a shell that doesn't report, as Joel's, each would tell any process
    of his what he searched, found or opened long after. The step into Programs here is what
    the last two would have told of.
    """
    mark = shell.mark()
    answered = shell.as_account(shell.ipc("searching", "applications")).strip()
    assert answered == "refused", f"a shell with reports off took the ask: {answered}"
    logged_until(shell, mark, re.compile(r"(launcher: searching refused)"))
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in("programs", selecting="Programs")
    shell.step_in()
    shell.launcher_until(lambda shown: bool(shown["held"]))
    inside = shell.showing()
    shell.close_launcher()
    assert inside["placeSearch"] is None, (
        f"a shell with reports off said the search of the place it held, {inside['held']}:"
        f" {inside['placeSearch']}"
    )
    made = shell.made()
    assert sum(made["rows"].values()) > 0, f"the shell made no row to say: {made['rows']}"
    assert made["lately"] == {}, (
        f"a shell with reports off named the rows it made lately: {made['lately']}"
    )
    for call in ("traced", "tracedLatest"):
        spans = shell.as_account(shell.ipc(call)).strip()
        assert spans == "[]", f"a shell with reports off said its spans, asked {call}: {spans}"
