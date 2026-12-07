"""What a terminal is told typing finds, with the launcher left shut, on niri.

modules/quickshell/checks/terminal.nix runs this through pytest in tests/lib/nested-niri.sh, with
the shell launcher_on_niri.py starts once a run, the to-do daemon serving what a receptors'
folder keeps and the notices daemon searching the notices that came, as the account's do.
`launcher find` asks the shell's `found` for what typing its words at the top of the launcher
finds (Launcher.qml's foundToTerminal), which reads the search's own rule rather than one of its
own, so here it's asked as the terminal's launcher asks it, and by the real launcher, and held
to what the launcher lists once the same words are typed into it.

The rows found are the changes a review is asked of Joel on, which live nowhere but in what
typing finds (modules/to-do/Caught.qml), so whether typing "reviews" finds them could only be
seen by typing it at his desk. Each is caught as its receptor keeps it: an items file written
whole and renamed into the folder, which the daemon hears.
"""

from __future__ import annotations

import json
import os
import shlex
import shutil
import time
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import TYPE_CHECKING, cast

import launcher_on_niri

if TYPE_CHECKING:
    from collections.abc import Callable

    import pytest
    from launcher_on_niri import Json, Shell

# The changes GitHub's receptor keeps and each one's row. The daemon serves the longest waiting
# first, which is godwit's, and unpicked the search lists the shorter name first, which is
# tern's, so the order a terminal is told in is the search's and never the order they came in.
CHANGES = [("jsama/godwit", 7, timedelta(hours=3)), ("jsama/tern", 12, timedelta(hours=1))]
TERN = "Review jsama/tern#12"
GODWIT = "Review jsama/godwit#7"
# A review whose repository holds a hyphen, so a word opening with one finds it and no other.
PLOVER = "Review jsama/sea-plover#3"
# What a review's row says at its side, until the node says which cell it fed.
SIDE = "asked of you \u00b7 no cell has this"
# A notice by a word nothing else here is named by, which only the notices daemon's search
# finds once it's gone from the screen.
NOTICE = "Pratincole"
# The collection past notices are found in, as the launcher names it.
NOTICES = "Notices"
# Words the open list in a case isn't typed with, which find one review with it shut, so
# an open launcher searched for a terminal would tell of a row.
OTHER = "review tern"
POLL = 0.1
# How the terminal's launcher exits on words that find nothing, and on a launcher left open
# or an answer that hadn't come, each of which may find rows asked again.
NOT_FOUND = 66
TRY_AGAIN = 75
# How often an ask of a launcher still opening is tried: a busy builder can answer it only
# after the opening filled by itself, which proves nothing of an opening.
OPENINGS_TRIED = 4
# Longer than a daemon takes to answer a search, so an answer that would search an open list
# again has come, and longer than the moment after a find in which its searches are let go
# (Launcher.qml's foundResting), so a find that armed it over an open list has let them go.
RESTED = 2.5


# The shell, started once for the file's cases, and the launcher closed after each.
shell = launcher_on_niri.shell
launcher_closed_after = launcher_on_niri.launcher_closed_after


def kept(shell: Shell, changes: list[tuple[str, int, timedelta]]) -> None:
    """Write GitHub's items file as its receptor does, keeping these changes."""
    now = datetime.now(UTC)
    items = [
        {
            "repo": repo,
            "number": number,
            "reason": "review-asked",
            "since": (now - waited).strftime("%Y-%m-%dT%H:%M:%SZ"),
        }
        for repo, number, waited in changes
    ]
    written = json.dumps({"source": "github", "realm": "home", "items": items})
    launcher_on_niri.laid_whole(shell.receptors() / "github.items.json", written)


def found(shell: Shell, typed: str) -> Json:
    """Give what the shell says typing these words finds, asked once."""
    return cast("Json", json.loads(shell.as_account(shell.ipc("found", shlex.quote(typed)))))


def settled(shell: Shell, typed: str) -> Json:
    """Ask what typing finds again while it says an answer is coming, as the launcher does."""
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    told = found(shell, typed)
    while told["reading"]:
        assert time.monotonic() < deadline, f"typing {typed} was still being read: {told}"
        time.sleep(POLL)
        told = found(shell, typed)
    return told


def names(told: Json) -> list[str]:
    """Give the names of the rows found, in the order they were told."""
    return [row["name"] for row in told["rows"]]


def served(shell: Shell, typed: str, passes: Callable[[list[str]], bool]) -> Json:
    """Give what typing finds once the to-do daemon has served what its folder was just given.

    The wait is for the daemon to hear its folder and the shell to join its rows, never for
    a find to settle: a case of what one ask gives asks `found` itself.
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    told = found(shell, typed)
    while not passes(names(told)):
        assert time.monotonic() < deadline, f"typing {typed} from a terminal still found: {told}"
        time.sleep(POLL)
        told = found(shell, typed)
    return told


def both(rows: list[str]) -> bool:
    """Say whether both reviews are among the rows."""
    return TERN in rows and GODWIT in rows


def launcher(shell: Shell, *words: str, notes: Path | None = None) -> tuple[int, str]:
    """Run the real launcher in a terminal against the check's shell, and give how it went.

    It asks through a qs of its own (LAUNCHER_QS), which here is Quickshell's given the
    folder the check's shell runs from, so every argument the launcher gives qs reaches it.
    What it printed is what a script reads, its stdout alone; what it said beside that, on
    stderr, is written to `notes` where one is given.
    """
    qs = shell.log.parent / "qs-of-the-shell"
    if not qs.exists():
        asked = f'exec qs -p {shlex.quote(str(shell.folder))} "$@"'
        qs.write_text(f"#!{shutil.which('bash')}\n{asked}\n")
        qs.chmod(0o755)
    run = ["env", f"LAUNCHER_QS={qs}", os.environ["LAUNCHER"], *words]
    typed = " ".join(shlex.quote(word) for word in run)
    return shell.execute(typed if notes is None else f"{typed} 2> {shlex.quote(str(notes))}")


def a_short_list_is_printed_and_noted(shell: Shell) -> None:
    """With the notices' answer never coming, hold find to its rows and to its note beside them.

    What another collection found is a list all the same, so it's printed and the exit is a
    list's; that the notices hadn't answered is said on stderr, where a script reading the
    rows never meets it, so a short list is never read as a whole one.
    """
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    notes = shell.log.parent / "find-notes"
    status, printed = launcher(shell, "find", OTHER, notes=notes)
    noted = notes.read_text()
    assert status == 0, f"rows found with an answer awaited, find exited {status}: {noted}"
    assert TERN in printed, f"the review found wasn't printed beside the wait: {printed}"
    assert NOTICES not in printed, f"the wait was said among the rows a script reads: {printed}"
    assert NOTICES in noted, f"a short list didn't say whose answer hadn't come: {noted!r}"
    assert noted.count("\n") == 1, f"the note ran past its one line: {noted!r}"
    assert TERN not in noted, f"a row was printed with the note: {noted!r}"


def search_of(shell: Shell, place: str) -> Json:
    """Give how a place's search of its daemon stands (ReadyRows.qml's searchState)."""
    return cast("Json", json.loads(shell.searching(place)))


def searches_ended(shell: Shell) -> int:
    """Give how many times Quests' search was ended, as each collection's is let go.

    Quests is one a find gathers from and a closing ends; no daemon serves it here, so the
    count says only that it was told to let go, and tests/quests.qml sees what it held go.
    """
    return int(search_of(shell, "quests")["ended"])


def test_typing_reviews_from_a_terminal_finds_each_review_caught(shell: Shell) -> None:
    """Typing "reviews" finds every change a review is asked on, and opens nothing to do it."""
    kept(shell, CHANGES)
    told = served(shell, "reviews", both)
    assert told["found"] == "reviews", f"what was typed isn't said back: {told}"
    sides = {row["name"]: row.get("side") for row in told["rows"]}
    assert sides[TERN] == SIDE, f"a review's row doesn't say how it was caught: {told}"
    assert sides[GODWIT] == SIDE, f"a review's row doesn't say how it was caught: {told}"
    shown = shell.showing()
    assert not shown["open"], f"asking what typing finds opened the launcher: {shown}"
    assert shown["typed"] == "", f"asking what typing finds typed into the launcher: {shown}"


def test_a_terminal_is_told_what_the_launcher_lists_for_the_same_words(shell: Shell) -> None:
    """Every row a terminal is told of is listed by typing, in the order typing lists them.

    The launcher may list more, as a row that ends a search, which only an open list makes.
    The two reviews are served godwit first and listed tern first, so an answer in the order
    they came in, rather than the search's, is told apart.
    """
    kept(shell, CHANGES)
    told = names(served(shell, "reviews", both))
    assert told.index(TERN) < told.index(GODWIT), f"unpicked, the shorter name leads: {told}"
    shell.answer("reviews")
    shell.launcher_until(lambda shown: both(shown["rows"]))
    listed = shell.showing()["rows"]
    assert [name for name in listed if name in told] == told, (
        f"a terminal was told {told} where typing lists {listed}"
    )
    shell.close_launcher()


def test_a_review_says_after_its_name_only_a_word_its_name_lacks(shell: Shell) -> None:
    """A review typed for by "reviews" is handed no word to say; typed on with "ch", "changes".

    "reviews" stood in quotes after every review's name (WCJQSG, 2026-12-07): the name says
    Review, and the row's other words hold its plural. The same row found by a word no name
    says is handed it, so a row that says nothing is told from one whose word never comes.
    """
    kept(shell, CHANGES)
    served(shell, "reviews", both)

    def handed(typed: str) -> Json:
        """Type this and give the review selected, as its drawn row was handed it."""
        shell.answer(typed)
        shell.launcher_until(
            lambda shown: (
                shown["typed"] == typed
                and (shown["selected"] or {}).get("name") in (TERN, GODWIT)
                and shown["selected"]["also"] is not None
            )
        )
        selected = cast("Json", shell.showing()["selected"])
        shell.close_launcher()
        return selected

    plural = handed("reviews")
    assert plural["also"] == "", (
        f"a review's row says {plural['also']!r} after a name that says it: {plural}"
    )
    other = handed("reviews ch")
    assert other["also"] == "changes", (
        f"a review found by a word its name lacks says {other['also']!r} after it: {other}"
    )


def test_what_was_picked_orders_what_a_terminal_is_told_before_any_opening(shell: Shell) -> None:
    """Picks kept from before a restart order a find asked before the launcher has opened.

    The search takes what's been picked as the launcher opens, so a find made shut once read
    the last opening's, and none at all in a shell not yet opened: godwit, picked three times
    for other words, leads tern in the list typed and followed it in what a terminal was told.
    """
    kept(shell, CHANGES)
    told = served(shell, "reviews", both)
    godwit = next(row["id"] for row in told["rows"] if row["name"] == GODWIT)
    state = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state")
    files = [folder / "launcher-picks.json" for folder in state.glob("quickshell/by-shell/*")]
    assert files, f"the shell keeps no state under {state} to keep its picks in"
    before: dict[Path, str | None] = {}

    def teach() -> None:
        picked = {"godwit": {godwit: {"n": 3, "c": 3, "t": int(time.time() * 1000)}}}
        for path in files:
            before[path] = path.read_text() if path.exists() else None
            path.write_text(json.dumps(picked))

    def put_back() -> None:
        for path, text in before.items():
            if text is None:
                path.unlink(missing_ok=True)
            else:
                path.write_text(text)

    try:
        shell.restart(teach)
        told_now = names(served(shell, "reviews", both))
        assert told_now.index(GODWIT) < told_now.index(TERN), (
            f"asked before any opening, what was picked didn't lead: {told_now}"
        )
        shell.answer("reviews")
        shell.launcher_until(lambda shown: both(shown["rows"]))
        listed = shell.showing()["rows"]
        assert [name for name in listed if name in told_now] == told_now, (
            f"a terminal was told {told_now} where typing lists {listed}"
        )
        shell.close_launcher()
    finally:
        shell.restart(put_back)


def test_a_collections_best_is_said_coming_until_its_daemon_answers(shell: Shell) -> None:
    """While its daemon hasn't answered a notice is said coming, then found, and searches rest.

    A collection a daemon searches answers its first ask with what stood before the answer,
    so a find that asked once listed no notice and said it had read everything; the launcher
    in a terminal asks again only while it's told an answer is coming. With the notices
    daemon held, every ask says it's the notices' answer that's coming and lists no notice,
    and the real launcher, its few seconds spent, exits as on an answer that hadn't come,
    never as on a miss; what another collection finds meanwhile it prints as a list, the
    wait said beside it on stderr. No closing follows a find, so each collection is told to
    let go of what it searched a moment after, or as the launcher next opens, as a closing
    tells it.
    """
    with shell.told(f"shows card {NOTICE}"):
        shell.as_account(f"notify-send --expire-time=1000 {NOTICE} 'a notice to find'")
    shell.notices_gone()
    with launcher_on_niri.notices_stopped():
        held = found(shell, NOTICE.lower())
        deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
        # Another collection's first answer may still be on its way for a moment too.
        while held["awaits"] != [NOTICES]:
            assert NOTICES in held["awaits"], (
                f"its daemon held, the notices' answer wasn't said coming: {held}"
            )
            assert time.monotonic() < deadline, f"more than the notices stayed awaited: {held}"
            time.sleep(POLL)
            held = found(shell, NOTICE.lower())
        assert held["reading"], f"an answer awaited wasn't said still being read: {held}"
        assert NOTICE not in names(held), f"a notice was found with its daemon held: {held}"
        status, printed = launcher(shell, "find", NOTICE.lower())
        assert status == TRY_AGAIN, f"its answer never coming, find exited {status}: {printed}"
        a_short_list_is_printed_and_noted(shell)
    told = settled(shell, NOTICE.lower())
    assert NOTICE in names(told), f"the notices' answer came and it still isn't found: {told}"
    assert told["awaits"] == [], f"settled, a terminal was told an answer is coming: {told}"
    # Left shut, the searches are let go a moment after the terminal last asked.
    ended = searches_ended(shell)
    settled(shell, NOTICE.lower())
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while searches_ended(shell) == ended:
        assert time.monotonic() < deadline, "no search was let go after a find"
        time.sleep(POLL)
    # And at once as the launcher opens, where that's sooner than the moment.
    ended = searches_ended(shell)
    settled(shell, NOTICE.lower())
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    assert searches_ended(shell) > ended, "an opening didn't let a find's searches go"
    shell.close_launcher()


def test_an_open_launcher_is_asked_nothing_and_left_as_it_was(shell: Shell) -> None:
    """Asked over an open list of other words, nothing is searched and the selection stays.

    A collection a daemon searches tells the launcher once its answer comes, whoever asked,
    and an open launcher then searched what's typed afresh, its selection back on the first
    row under Joel's Return. So an open launcher is asked nothing, and says it's open; the
    real launcher waits a few seconds for it to shut, then exits as on a thing to ask again.
    """
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    assert TERN in names(settled(shell, OTHER)), f"shut, {OTHER!r} didn't find its review"
    shell.answer("reviews")
    shell.launcher_until(lambda shown: both(shown["rows"]))
    rows = shell.showing()["rows"]
    shell.down_to(max(TERN, GODWIT, key=rows.index))
    before = shell.showing()
    searches = launcher_on_niri.searched(shell)
    ended = searches_ended(shell)
    told = found(shell, OTHER)
    assert told["open"] is True, f"an open launcher didn't say it's open: {told}"
    assert told["reading"] is True, f"an open launcher didn't say to ask again: {told}"
    assert told["rows"] == [], f"an open launcher was searched for a terminal: {told}"
    status, printed = launcher(shell, "find", *OTHER.split())
    assert status == TRY_AGAIN, f"over an open launcher, find exited {status}: {printed}"
    time.sleep(RESTED)
    after = shell.showing()
    assert after["rows"] == before["rows"], f"asking over an open list changed it: {after}"
    assert after["selected"]["name"] == before["selected"]["name"], (
        f"asking over an open list moved the selection: {after['selected']}"
    )
    assert after["typed"] == "reviews", f"asking over an open list changed what's typed: {after}"
    assert launcher_on_niri.searched(shell) == searches, "asking searched the open list again"
    assert searches_ended(shell) == ended, "asking let go of what the open list had searched"
    shell.close_launcher()


def test_a_launcher_still_opening_is_asked_nothing(
    shell: Shell, capsys: pytest.CaptureFixture[str]
) -> None:
    """Asked between the chord and its fill, the launcher says it's open and searches none.

    Its card takes Joel's keys before it says it's open, so a find let through then would
    gather, and the opening that follows would let go of the search his first letters had
    just asked. Niri is held, so nothing it presents fills the opening in; left to itself
    the opening fills as its wait for niri gives up, half a second on (Launcher.qml's
    fillUnpresented), so an ask whose answer came after that proves nothing of an opening
    and is tried again, up to OPENINGS_TRIED times, as the share's case of a kept opening is
    (council 000010 over #8548). A try is late only where the shell's own record of the
    opening says its wait for niri filled it: one filled by anything else was filled by the
    ask or the product and fails as that, however long the try took (`stood`); every try's
    answer is held to the rule, an open launcher's being the same; and a late try says so
    past pytest's capture, so the build's log holds a race a later try won (councils 000011
    and 000015). Each try is judged by what was read under the held niri before anything
    waits on the launcher let go, so a wrong opening fails saying what find told and how it
    stood, never as a wait that ran out (council 000016).
    """
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    shell.unshared()
    late: list[str] = []
    while True:
        told, still, took, before = asked_while_opening(shell)
        assert told.get("open") is True, f"a launcher begun opening didn't say it's open: {told}"
        assert told.get("rows") == [], f"a launcher begun opening was searched: {told}"
        # Only an opening already filled has a record that says what filled it.
        opening = filled_since(shell, before) if still.get("open") else {}
        how = stood(still, opening)
        if how == "opening":
            shut(shell)
            break
        assert how == "late", (
            f"{took} ms after its chord, with niri held, the opening was {how}: the launcher "
            f"showed {still}, its record of the opening is {opening}, and find told {told}"
        )
        late.append(f"answered and read {took} ms after its chord")
        with capsys.disabled():
            tried = f"try {len(late)} of {OPENINGS_TRIED}"
            print(f"find's ask of an opening was {late[-1]}, the opening filled, on {tried}")
        assert len(late) < OPENINGS_TRIED, (
            f"the opening's wait for niri had filled it by the time the ask was answered, on "
            f"every try, as a builder too busy for the case gives: {late}"
        )
        shut(shell)


def test_an_opening_its_wait_for_niri_filled_is_a_late_try(shell: Shell) -> None:
    """Asked once a held niri's opening has filled by itself, a try is late and told the same.

    No builder is busy to order, so the late try the opening's case is tried again for is
    made here: the ask waits under the held niri until the launcher says it's open, which
    only its wait for niri giving up brings there (Launcher.qml's fillUnpresented), and the
    shell's record of that opening has to say so, as `stood` reads it, with the ask answered
    as an open launcher's is. Without it the word a late try rests on was only read in the
    product, never heard from it (council 000016 over #8612).
    """
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    shell.unshared()
    told, still, took, before = asked_while_opening(shell, filled=True)
    opening = filled_since(shell, before)
    how = stood(still, opening)
    assert how == "late", (
        f"asked {took} ms after its chord, once a held niri's opening had filled, the opening "
        f"was {how}: the launcher showed {still}, its record of the opening is {opening}, and "
        f"find told {told}"
    )
    assert told.get("open") is True, f"a launcher filled and open didn't say it's open: {told}"
    assert told.get("rows") == [], f"a launcher filled and open was searched: {told}"
    shut(shell)


def stood(still: Json, opening: Json) -> str:
    """Say how a try's opening stood once its ask was answered, by what the shell says of it.

    "opening" while it still waited to be filled, which is the try the case is after;
    "late" where its wait for niri had given up and filled it (Launcher.qml's
    fillUnpresented), which no ask does and a busy builder gives; else what's wrong with it.
    """
    if still.get("opening") and not still.get("open"):
        return "opening"
    if not still.get("open"):
        return "neither opening nor open"
    if opening.get("filledBy") == "unpresented":
        return "late"
    return f"filled by {opening.get('filledBy')!r}, not by its wait for niri giving up"


def test_only_an_opening_its_own_wait_filled_is_tried_again() -> None:
    """A try still opening is the one wanted, and only a fill by the wait for niri is late.

    The opening case's shell rarely gives it a late try, or a wrong one, to judge, so what
    it makes of each is held here, as the share's case holds its own (opening-on-niri).
    """
    opening, filled = {"opening": True, "open": False}, {"opening": False, "open": True}
    shut, wrong = "neither opening nor open", "not by its wait for niri giving up"
    wanted: list[tuple[Json, Json, str]] = [
        (opening, {}, "opening"),
        # Still opening is judged first: its record isn't filled yet, whatever an old one says.
        (opening, {"filledBy": "key"}, "opening"),
        (filled, {"filledBy": "unpresented"}, "late"),
        ({"opening": True, "open": True}, {"filledBy": "unpresented"}, "late"),
        ({"opening": False, "open": False}, {"filledBy": "unpresented"}, shut),
        ({}, {}, shut),
        *(
            (filled, {"filledBy": filler}, f"filled by {filler!r}, {wrong}")
            for filler in ("frame", "presented", "key", "share", "click", "", None)
        ),
        (filled, {}, f"filled by None, {wrong}"),
    ]
    judged = [(still, record, stood(still, record)) for still, record, _ in wanted]
    assert judged == wanted, f"the tries were judged: {judged}"


def asked_while_opening(shell: Shell, *, filled: bool = False) -> tuple[Json, Json, int, int]:
    """Ask what words find of a launcher begun opening under a held niri.

    Gives what it told, what the launcher showed just after, by which the caller knows
    whether the opening still stood once the ask was answered, how many milliseconds after
    its chord the launcher was read, timed from before the chord, and the number of the
    last opening recorded before this one. Filled, the ask waits for the opening to have
    filled by itself first. The launcher is left as niri let go finds it, for the caller to
    judge what was read before it waits on anything (`shut`).
    """
    # Only a launcher that has kept home begins an opening; one still warming opens whole in
    # the turn it's asked, which would read here as the product's fault and be this case's.
    shell.launcher_until(lambda shown: not shown["open"] and shown.get("kept"))
    before = numbered(openings(shell))
    with launcher_on_niri.niri_held():
        chord = time.monotonic()
        shell.as_account(shell.ipc("toggle"))
        deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
        shown = shell.showing()
        while not (shown["open"] or (shown["opening"] and not filled)):
            assert time.monotonic() < deadline, f"the launcher never began opening: {shown}"
            time.sleep(POLL)
            shown = shell.showing()
        told = found(shell, "reviews")
        still = shell.showing()
        took = round((time.monotonic() - chord) * 1000)
    return told, still, took, before


def filled_since(shell: Shell, before: int) -> Json:
    """Give the shell's record of the opening after the one numbered, saying what filled it.

    One that will never say, as an opening made whole rather than kept, or one that hasn't
    by the time the wait is up, is given as it stands, and none recorded as empty: the
    caller then says what was wrong with the opening beside what find told, where a wait
    running out here would say nothing of either (council 000016 over #8612).
    """
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while True:
        each = openings(shell)
        fresh = numbered(each) > before
        if fresh and ("filled" in each[-1] or not each[-1].get("kept")):
            return each[-1]
        if time.monotonic() > deadline:
            return each[-1] if fresh else {}
        time.sleep(POLL)


def shut(shell: Shell) -> None:
    """Close the launcher a try left opening or open, once niri let go has given it the keys."""
    shell.launcher_ready()
    shell.close_launcher()


def openings(shell: Shell) -> list[Json]:
    """Give the shell's records of its last openings, each saying what filled it once filled."""
    return cast("list[Json]", json.loads(shell.as_account(shell.ipc("openings"))))


def numbered(each: list[Json]) -> int:
    """Give the number of the last opening recorded, as only the last few are kept."""
    return cast("int", each[-1].get("nth", len(each))) if each else 0


def test_the_real_launcher_prints_what_its_words_find(shell: Shell) -> None:
    """`launcher find` reaches the shell with its words, prints the rows, and exits on a miss."""
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    status, printed = launcher(shell, "find", "--json", "reviews")
    assert status == 0, f"launcher find --json reviews exited {status}: {printed}"
    assert both(names(cast("Json", json.loads(printed)))), f"it printed: {printed}"
    status, printed = launcher(shell, "find", "reviews")
    assert status == 0, f"launcher find reviews exited {status}: {printed}"
    assert "tern#12" in printed, f"its rows as a terminal reads them: {printed}"
    assert "godwit#7" in printed, f"its rows as a terminal reads them: {printed}"
    # Two words are typed as one line, a space between: both reviews hold "review", one "tern".
    status, printed = launcher(shell, "find", "--json", "review", "tern")
    assert status == 0, f"launcher find --json review tern exited {status}: {printed}"
    assert TERN in names(cast("Json", json.loads(printed))), f"it printed: {printed}"
    status, printed = launcher(shell, "find", "qzxvkjw")
    assert status == NOT_FOUND, f"words that find nothing exited {status}: {printed}"
    # A word opening with a hyphen, typed after `--` as the usage says, reaches the shell as
    # a word: the real qs takes it as the function's argument, not an option of its own.
    status, printed = launcher(shell, "find", "--", "-qzxvkjw")
    assert status == NOT_FOUND, f"a word opening with a hyphen exited {status}: {printed}"
    # And it's the word the search is given, hyphen and all, which a miss alone wouldn't
    # say: a review whose name holds it is found by it, and the shell says back the word it
    # searched for (council 000011 over #8548).
    kept(shell, [*CHANGES, ("jsama/sea-plover", 3, timedelta(hours=2))])
    served(shell, "plover", lambda rows: PLOVER in rows)
    status, printed = launcher(shell, "find", "--json", "--", "-plover")
    assert status == 0, f"launcher find --json -- -plover exited {status}: {printed}"
    hyphened = cast("Json", json.loads(printed))
    assert hyphened["found"] == "-plover", f"the shell searched for another word: {printed}"
    assert names(hyphened) == [PLOVER], f"it printed: {printed}"
    # The shell is one for the whole file, so the third change goes before the case ends:
    # a case after this that compares whole lists would else read one with it and one
    # without, as the daemon hears the next case's folder (council 000016 over #8612).
    kept(shell, CHANGES)
    served(shell, "plover", lambda rows: PLOVER not in rows)


def test_a_review_no_longer_kept_is_no_longer_found(shell: Shell) -> None:
    """A change its receptor let go of is gone from what typing finds, the other still there."""
    kept(shell, CHANGES)
    served(shell, "reviews", both)
    kept(shell, CHANGES[1:])
    served(shell, "reviews", lambda rows: GODWIT not in rows and TERN in rows)


def test_words_that_find_nothing_are_told_no_row(shell: Shell) -> None:
    """Words no row holds find nothing, said as no rows, which the terminal exits apart on."""
    told = settled(shell, "qzxvkjw")
    assert told["rows"] == [], f"words no row holds found: {told}"
    assert told["found"] == "qzxvkjw", f"what was typed isn't said back: {told}"
