"""What a walk from outside does with an act that is his own Return's alone, on niri.

modules/quickshell/checks/terminal.nix runs this through pytest inside tests/lib/nested-niri.sh,
the Home Network served by the eero daemon's stand-in (tests/desktop/stand-ins/stand-in-eero.py),
which says each act it is asked in its log. A catalogue run never does such an act, and
offers it only while his own Ask answers (served by tests/stand-in-held-ask.py) and he still
stands on the question he put, as pi-ask's tool asks one: from a shut launcher, over one he is
in, once he has typed on or moved to another row, or under his talk line, it offers nothing
and opens nothing, and says which of the two kept it back. A terminal's `launcher do` asks
before it. The rule is held case by case in tests/walked.qml; this holds that the launcher's
two walks ask it of a real row, named by the words its daemon's key has.
"""

from __future__ import annotations

import functools
import json
import os
import shlex
import time
from pathlib import Path
from typing import TYPE_CHECKING, cast

import launcher_on_niri

if TYPE_CHECKING:
    from launcher_on_niri import Json, Shell

# The Home Network's act that tests the line, as the eero daemon serves it
# (modules/eero/tests/rows.json): the key language's :speedtest, which starts something and
# ends nothing, under a verb the catalogue's guess passes.
SPEED_TEST = "Run a Speed Test"
# What the stand-in says in its log of that act, each time it is asked it.
ACTED = "acted speedtest"
# How long the catalogue has to list the daemon's rows, and an act to reach the stand-in's
# log, in seconds.
WITHIN = 30.0
# How often each is looked for again, in seconds.
AGAIN = 0.2
# What parts the names of the places a catalogue entry sits in.
STEP = " \u203a "
# How many Returns his_return presses on an offered row: the opening's quiet drops one that
# comes inside it, and the next comes after it has ended.
RETURNS = 4
# How a run that offers nothing ends: the call that works.
ASKS_FIRST = "from a terminal, `launcher do` asks before it"
# What such a run says where no question of his to Ask waits, and where one does and he has
# gone on from it: told apart, so each case fails for its own ground.
UNASKED = "only where he waits on Ask for it"
GONE_ON = "he has gone on from it"
# A question for Ask, whose stand-in leaves every one unanswered until it's stopped, that
# nothing else the launcher finds answers.
HELD_QUESTION = "would zzyx never end?"
# Another, since Ask's row for a question already put says how that one ended.
HELD_AGAIN = "would zzyx ever begin?"
# A third, and what he types on from it: a question still, so Ask's row stays under Return.
HELD_LEFT = "would zzyx stay put?"
TYPED_ON = " or go?"
# One the meaning daemon's stand-in is told means things too, which then stand below Ask's
# row for him to move to: a question's letters find nothing, so only a meaning puts a row there.
HELD_BESIDE = "would zzyx sit beside?"
# One asked under his talk line, which has his keys while it is up.
HELD_UNDER = "would zzyx wait under?"
# How many of the keys meant a failure names, the stand-in being told of every thing.
NAMED = 8
# What Ask's row is named while its question is asked and nothing is said yet (Ask.qml).
ASKING = "\u2026"
# Words a run gives with the speed test, which takes none.
GIVEN = "as fast as it goes"
# How the answer of an act offered with words it doesn't take ends.
OFFERED_UNKEPT = "ready for Return; the words given were not kept"


# The shell, started once for the file's cases.
shell = launcher_on_niri.shell
# The launcher closed after each case, so one failing with it open fails alone: three begin
# from shut, and each failed in its first wait by another's fault (2026-12-14).
launcher_closed_after = launcher_on_niri.launcher_closed_after


def eero_said(shell: Shell) -> Path:
    """Give the file the eero daemon's stand-in writes what it was asked in."""
    return shell.log.parent / "eero.log"


def acted(shell: Shell) -> int:
    """Count the speed tests the stand-in was asked to start."""
    return eero_said(shell).read_text().count(ACTED)


def speed_test(shell: Shell) -> Json:
    """Wait for the Home Network's speed test to be listed to a walk, and give its entry."""
    deadline = time.monotonic() + WITHIN
    while True:
        listed = cast("list[Json]", json.loads(shell.as_account(shell.ipc("list"))))
        rows = [one for one in listed if one["words"] == SPEED_TEST]
        if rows:
            return rows[0]
        names = [one["words"] for one in listed]
        assert time.monotonic() < deadline, f"{SPEED_TEST} was never listed to a walk: {names}"
        time.sleep(AGAIN)


def taken_or_dropped(dropped: int, shown: Json) -> bool:
    """Say whether a Return was taken, its line written, or counted past `dropped` by a quiet."""
    return shown["command"] is not None or shown["quietDropped"] != dropped


def his_return(shell: Shell) -> Json:
    """Press Return on an offered row, as he would, and give what the launcher shows once taken.

    The opening's quiet drops a Return that comes inside it, which the launcher counts, so that
    one is pressed again once the quiet's length has passed. A Return the launcher neither
    counts nor takes fails the wait, as one held back for a key typed first would. Each is
    pressed only once the launcher holds the keys, so one niri gave to another window, which
    moves nothing here either, fails before it is sent and says what niri holds.
    """
    for _ in range(RETURNS):
        keyed = shell.shut_or_keyed()
        assert keyed["open"], f"the launcher shut under the offered row: {keyed['selected']}"
        dropped = shell.showing()["quietDropped"]
        shell.send_key("ret")
        shell.until_or_niri_says(functools.partial(taken_or_dropped, dropped))
        shown = shell.showing()
        if shown["command"] is not None:
            return shown
        time.sleep(launcher_on_niri.LINK_QUIET)
    message = f"{RETURNS} Returns on the offered row were each dropped: {shell.showing()}"
    raise AssertionError(message)


def terminal_did(shell: Shell, steps: list[str], path: list[str], *, sure: bool) -> Json:
    """Ask as a terminal's `launcher do` does, by names or by the path it was asked back."""
    said = {"steps": steps, "path": path, "words": "", "sure": sure}
    answer = shell.as_account(shell.ipc("doing", shlex.quote(json.dumps(said))))
    return cast("Json", json.loads(answer))


def asked_and_waiting(shell: Shell, question: str) -> None:
    """Open the launcher from shut and put Ask a question, left on its row as it is asked."""
    shell.launcher_until(lambda shown: not shown["open"])
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in(question, "Ask")
    shell.send_key("ret")
    shell.launcher_until(lambda shown: (shown["selected"] or {}).get("name") == ASKING)


def told_things() -> list[str]:
    """Give the key of each thing the launcher has told the meaning daemon's stand-in of.

    Every one but the spots, so which row comes to stand below Ask's is no matter of which
    key sorts first: the first alone was the case's subject by alphabet, and one the list
    folds away at home would have failed it for no fault of the rule (a council, 2026-12-14).
    """
    known = Path(os.environ["XDG_RUNTIME_DIR"]) / "meaning-known"
    deadline = time.monotonic() + WITHIN
    while True:
        told = known.read_text().splitlines() if known.exists() else []
        things = [key for key in told if not key.startswith("spot:")]
        if things:
            return things
        assert time.monotonic() < deadline, f"the launcher told the meaning daemon nothing: {told}"
        time.sleep(AGAIN)


def row_beside_asks(shell: Shell, meant: list[str]) -> str:
    """Wait for a row that isn't the act's own to stand below Ask's, and give its name.

    On the act's row he would stand on what the run names, a weaker case than moving off it.
    """
    asked = Path(os.environ["XDG_RUNTIME_DIR"]) / "meaning-asked"
    deadline = time.monotonic() + WITHIN
    while True:
        rows = shell.showing()["rows"]
        beside = [name for name in rows if name not in (ASKING, SPEED_TEST)]
        if beside:
            return str(beside[0])
        searched = asked.read_text().splitlines() if asked.exists() else []
        told = f"{len(meant)} keys were meant, the first {meant[:NAMED]}; it showed {rows}"
        waited = time.monotonic() < deadline
        assert waited, f"no row stood beside Ask's: {told}; the stand-in was asked: {searched}"
        time.sleep(AGAIN)


def test_a_catalogue_run_from_a_shut_launcher_opens_nothing(shell: Shell) -> None:
    """A run from outside, with the launcher shut, leaves it shut and says what works.

    The act starts something, so no Return runs it from the rows either: held only by what the
    catalogue guesses of a row's verb and by what d would ask before, it was done from outside
    with no key of his (a council, 2026-12-14). Offered from shut, it opened his launcher by
    itself on a row any program chose, with nothing of his asking for it (the same council).
    """
    entry = speed_test(shell)
    assert entry["disruptive"] is True, f"the catalogue lists it as done from outside: {entry}"
    shell.launcher_until(lambda shown: not shown["open"])
    before = acted(shell)
    did = cast("Json", json.loads(shell.as_account(shell.ipc("run", shlex.quote(entry["id"])))))
    assert "offered" not in did, f"the run offered it from a shut launcher: {did}"
    assert did.get("done") is False, f"the run said it done: {did}"
    assert str(did.get("said", "")).endswith(ASKS_FIRST), f"the run didn't say what works: {did}"
    # The run answers once the launcher has done all it does of it, so one read is enough.
    now = shell.showing()
    assert not now["open"], f"the run opened his launcher by itself: {now['selected']}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_run_over_a_launcher_he_is_in_offers_nothing(shell: Shell) -> None:
    """A run from outside, with the launcher open, moves nothing in it and says what works.

    Offered over a launcher he was in, the act took his place and stood under a Return he
    meant for the row he had selected (a council, 2026-12-14).
    """
    entry = speed_test(shell)
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    stood = (shell.showing()["selected"] or {}).get("name")
    assert stood != SPEED_TEST, f"the launcher opened on the speed test by itself: {stood}"
    before = acted(shell)
    did = cast("Json", json.loads(shell.as_account(shell.ipc("run", shlex.quote(entry["id"])))))
    assert "offered" not in did, f"the run offered it over a launcher in use: {did}"
    assert did.get("done") is False, f"the run said it done: {did}"
    assert str(did.get("said", "")).endswith(ASKS_FIRST), f"the run didn't say what works: {did}"
    now = shell.showing()
    assert now["open"], f"the launcher he was in was shut: {now['open']}"
    selected = (now["selected"] or {}).get("name")
    assert selected == stood, f"the run moved him from {stood} to {selected}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_run_while_his_own_ask_answers_is_offered_where_he_waits(shell: Shell) -> None:
    """A run from outside, while Ask answers what he asked, shows it ready for his Return.

    Ask's own tool makes such a run from the launcher he asked in and waits in: refused as in
    use, Ask could offer him nothing he asked it for (a read of the head, 2026-12-14). The
    offer drops the keys on their way as it came, and his Return on the row is then taken as
    from the rows: it writes the act's line, which a second would run. Words the run gave are
    said not kept, the act taking none.
    """
    entry = speed_test(shell)
    asked_and_waiting(shell, HELD_QUESTION)
    before = acted(shell)
    asked = shell.ipc("runWith", shlex.quote(entry["id"]), shlex.quote(GIVEN))
    did = cast("Json", json.loads(shell.as_account(asked)))
    assert did.get("offered") is True, f"the run, made while Ask answered, wasn't offered: {did}"
    assert did.get("done") is False, f"the run said it done: {did}"
    assert str(did.get("said", "")).endswith(OFFERED_UNKEPT), f"the run didn't say so: {did}"
    shell.launcher_until(
        lambda shown: shown["open"] and (shown["selected"] or {}).get("name") == SPEED_TEST
    )
    stands = shell.showing().get("quietStands")
    assert stands is True, f"the offer set no quiet over keys on their way: {stands}"
    # Off his question now, the offer standing: a second run is refused, not laid over it.
    again = cast("Json", json.loads(shell.as_account(asked)))
    assert "offered" not in again, f"a second run was laid over the offer: {again}"
    assert GONE_ON in str(again.get("said", "")), f"the second run didn't say why: {again}"
    under = (shell.showing()["selected"] or {}).get("name")
    assert under == SPEED_TEST, f"the second run moved him off the offered row to {under}"
    line = str(his_return(shell)["command"]["line"])
    assert "speedtest" in line, f"his Return on the offered row wrote another line: {line}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_run_once_he_has_typed_on_from_his_question_offers_nothing(shell: Shell) -> None:
    """A run from outside, while Ask answers a question he has typed on from, moves nothing.

    Read by Ask's stage alone, the offer came wherever in the launcher he had gone since he
    asked, taking his place while the question he had left still answered (a council,
    2026-12-14). Back on the question, the letters taken off, the same run is offered: the
    question waited all along, so it was his going that refused the first, and coming back
    is the way to the offer.
    """
    entry = speed_test(shell)
    asked_and_waiting(shell, HELD_LEFT)
    shell.type_in(TYPED_ON, "Ask")
    stood = shell.showing()
    before = acted(shell)
    did = cast("Json", json.loads(shell.as_account(shell.ipc("run", shlex.quote(entry["id"])))))
    assert "offered" not in did, f"the run was offered though he had typed on: {did}"
    assert GONE_ON in str(did.get("said", "")), f"the run didn't say he had gone on: {did}"
    assert str(did.get("said", "")).endswith(ASKS_FIRST), f"the run didn't say what works: {did}"
    now = shell.showing()
    assert now["typed"] == stood["typed"], f"the run took what he typed: {now['typed']!r}"
    selected = (now["selected"] or {}).get("name")
    was = (stood["selected"] or {}).get("name")
    assert selected == was, f"the run moved him from {was} to {selected}"
    for _ in TYPED_ON:
        shell.send_key("backspace")
    shell.launcher_until(
        lambda shown: (
            shown["typed"] == HELD_LEFT and (shown["selected"] or {}).get("name") == ASKING
        )
    )
    back = cast("Json", json.loads(shell.as_account(shell.ipc("run", shlex.quote(entry["id"])))))
    assert back.get("offered") is True, f"back on his question, the run wasn't offered: {back}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_run_once_he_has_moved_to_another_row_offers_nothing(shell: Shell) -> None:
    """A run from outside, while Ask answers and he is on another row his words found, is refused.

    Moving the selection changes neither the line nor the steps, so a rule that read only
    those offered still, and the act took his place under a Return he meant for the row he
    had moved to (a council, 2026-12-14). Back on Ask's reply, the rows below it standing
    yet, the same run is offered: it was the row he had moved to that refused it, and a rule
    that refused wherever a row stood below Ask's passed every case (the same council).
    """
    entry = speed_test(shell)
    means = Path(os.environ["XDG_RUNTIME_DIR"]) / "meaning-means.json"
    meant = told_things()
    means.write_text(json.dumps({HELD_BESIDE: meant}))
    try:
        asked_and_waiting(shell, HELD_BESIDE)
        beside = row_beside_asks(shell, meant)
        shell.down_to(beside)
        before = acted(shell)
        ran = shell.ipc("run", shlex.quote(entry["id"]))
        did = cast("Json", json.loads(shell.as_account(ran)))
        assert "offered" not in did, f"the run was offered though he was on another row: {did}"
        assert GONE_ON in str(did.get("said", "")), f"the run didn't say he had gone on: {did}"
        now = shell.showing()
        assert now["held"] == [], f"the run stepped him in: {now['held']}"
        selected = (now["selected"] or {}).get("name")
        assert selected == beside, f"the run moved him from {beside} to {selected}"
        assert now["typed"] == HELD_BESIDE, f"the run took what he typed: {now['typed']!r}"
        shell.down_to(ASKING)
        below = shell.showing()["rows"]
        assert beside in below, f"the row below Ask's went before the run back on it: {below}"
        back = cast("Json", json.loads(shell.as_account(ran)))
        assert back.get("offered") is True, f"back on Ask's reply, the run wasn't offered: {back}"
        assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"
    finally:
        means.unlink(missing_ok=True)


def test_a_run_while_his_talk_line_is_up_over_his_question_offers_nothing(shell: Shell) -> None:
    """A run from outside, while Ask answers under his talk line, is refused until it's away.

    The talk line has his keys while it is up, so a Return he presses is the line's and an
    offer under it would wait on a row he isn't at. No case held the term: with the launcher
    read as never talking, every check passed (a hand fault, 2026-12-14). The line put away,
    he is back on Ask's reply and the same run is offered.
    """
    entry = speed_test(shell)
    asked_and_waiting(shell, HELD_UNDER)
    before = acted(shell)
    ran = shell.ipc("run", shlex.quote(entry["id"]))
    line = shell.ipc("line")
    shell.as_account(line)
    try:
        shell.launcher_until(lambda shown: shown["line"]["up"])
        did = cast("Json", json.loads(shell.as_account(ran)))
        assert "offered" not in did, f"the run was offered under his talk line: {did}"
        assert GONE_ON in str(did.get("said", "")), f"the run didn't say he had gone on: {did}"
        now = shell.showing()
        selected = (now["selected"] or {}).get("name")
        assert selected == ASKING, f"the run moved him from Ask's reply to {selected}"
        assert now["line"]["up"], f"the run put his talk line away: {now['line']}"
    finally:
        if shell.showing()["line"]["up"]:
            shell.as_account(line)
        shell.launcher_until(lambda shown: not shown["line"]["up"])
    stood = shell.showing()
    under = (stood["selected"] or {}).get("name")
    assert stood["open"], f"the talk line took the launcher away with it: {stood['open']}"
    assert under == ASKING, f"the talk line left him on {under}, off Ask's reply"
    back = cast("Json", json.loads(shell.as_account(ran)))
    assert back.get("offered") is True, f"his talk line away, the run wasn't offered: {back}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_run_once_his_ask_is_stopped_offers_nothing(shell: Shell) -> None:
    """A run from outside, over a launcher opened again after his question stopped, is refused.

    Shutting the launcher stops what Ask was answering (Ask.qml), and only a question asked
    and not yet answered lets an offer come: one that read any question ever put as waiting
    would offer over every launcher he opened after his first. The question is typed again
    before the run, so he stands on Ask's reply to it as when it was offered and only its
    having stopped refuses: at home with nothing typed, where he stands refused it too, and
    no case failed for the stage (a council, 2026-12-14).
    """
    entry = speed_test(shell)
    asked_and_waiting(shell, HELD_AGAIN)
    shell.close_launcher()
    shell.as_account(shell.ipc("toggle"))
    shell.launcher_ready()
    shell.type_in(HELD_AGAIN, ASKING)
    stood = (shell.showing()["selected"] or {}).get("name")
    before = acted(shell)
    did = cast("Json", json.loads(shell.as_account(shell.ipc("run", shlex.quote(entry["id"])))))
    assert "offered" not in did, f"the run was offered once his question had stopped: {did}"
    assert UNASKED in str(did.get("said", "")), f"the run didn't say no question waits: {did}"
    assert str(did.get("said", "")).endswith(ASKS_FIRST), f"the run didn't say what works: {did}"
    selected = (shell.showing()["selected"] or {}).get("name")
    assert selected == stood, f"the run moved him from {stood} to {selected}"
    assert acted(shell) == before, f"eero was asked it: {eero_said(shell).read_text()}"


def test_a_terminals_do_asks_before_it_and_does_it_once_sure(shell: Shell) -> None:
    """`launcher do` asks before the speed test, and starts it, once, when it is sure.

    The stand-in answers each ask in the order it came, so the one start it counts after the
    sure ask is the terminal's: an offer or an ask before it that had reached eero would be
    counted too.
    """
    entry = speed_test(shell)
    before = acted(shell)
    steps = [name for name in str(entry["in"]).split(STEP) if name] + [SPEED_TEST]
    asking = terminal_did(shell, steps, [], sure=False)
    assert "asks" in asking, f"the terminal wasn't asked before it: {asking}"
    assert "done" not in asking, f"the terminal was told it done before it was sure: {asking}"
    did = terminal_did(shell, [], asking["path"], sure=True)
    assert did.get("done") is True, f"the terminal, sure, wasn't told it done: {did}"
    deadline = time.monotonic() + WITHIN
    while acted(shell) == before:
        assert time.monotonic() < deadline, f"eero was never asked it: {did}"
        time.sleep(AGAIN)
    assert acted(shell) == before + 1, f"eero was asked it more than once: {acted(shell) - before}"
