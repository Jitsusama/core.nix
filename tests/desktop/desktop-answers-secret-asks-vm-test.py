"""The desktop test's answers secret asks area.

Here the passwords daemon the shell runs answers an agent's secret ask, which the launcher draws
in Asks: Joel's own yes releases the value into the one command asked for, his r refuses it, and
a yes walked through the launcher's IPC, which any process running as him reaches, releases
nothing, as does one after an agent's run or walk onto Asks came between his Escape and his move.

tests/desktop/desktop.nix runs this through pytest inside the driver (tests/lib/vm_pytest.py), and
its opening comment says what the test proves. It proves the wiring alone, one path through each
connection. How long a line must be shown, a digest that changed, a command that ends first and
what the fence hides are the passwords daemon's own tests' (modules/passwords/tests/asks), which
run a stand-in bubblewrap; this test sends one file it empties, Docker's settings, through the
real one. What Asks sends for each press is asks-over's (modules/quickshell/tests/asks-over.qml).
Every test asks for the desktop, started once a run (desktop_session.py), and gives each ask a why
of its own, which its line's drawer says, so a line answered earlier is never taken for it. Each
test's asks are taken away after it, passed or failed, so any test runs alone.
"""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import re
import shlex
import time
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from collections.abc import Iterator

    from desktop_session import Desktop

# The one reference the machine lists (tests/desktop/desktop.nix's released), and the stand-in value
# op gives for it (tests/desktop/stand-ins/op-stand-in.sh).
RELEASED = "op://Keeping/Lighthouse Console/password"
STAND_IN = "stand-in-password"
# Where agents put their asks up, and the daemon its answers.
ASKS = "$XDG_RUNTIME_DIR/secret-asks"
# How long a yes may take to release and run on a quiet host, the fence and op's stand-in included.
RELEASING = dt.timedelta(seconds=30)
# The fence's list of what it hides, which the daemon reads at every ask and refuses every ask
# without, from the harness's install, which no VM has.
FENCE_LIST = (
    "~/.local/share/pi-packages/github.com/Jitsusama/agentic-harness.pi/current/data"
    "/fence-hidden.json"
)
# The tree the ask's command runs in, the one place besides the caches it may write.
TREE = "~/asked"
# Docker's settings with a registry's made-up login, which the fence's list empties for the
# command, and the settings saying nothing bound over them.
DOCKER = "~/.docker/config.json"
DOCKER_LOGIN = '{"auths": {"registry.example": {"auth": "ZG9ja2VyLW1hZGUtdXA="}}}'
EMPTIED = "{}"
# Past the key language's wait (300 ms) and the daemon's least time a line is shown (500 ms), so
# a second Return is neither taken for the first doubled nor refused as unread.
PAST_THE_READING = 1.0


@pytest.fixture
def asking(desktop: Desktop) -> Iterator[None]:
    """Give the daemon the fence's list and the ask a tree; after, take every ask away.

    An ask taken away is let go (modules/secret-asks/tests/daemon.rs), so one a failed test left
    waiting can't be answered by the next test's keys.
    """
    fence = json.dumps(
        {
            "version": 2,
            "home": [],
            "sshKept": [],
            "npmrc": None,
            "emptied": [{"path": ".docker/config.json", "when": ["auths"]}],
        }
    )
    desktop.as_account(
        f"mkdir -p $(dirname {FENCE_LIST}) $(dirname {DOCKER}) {TREE}"
        f" && printf %s {shlex.quote(fence)} > {FENCE_LIST}"
        f" && printf %s {shlex.quote(DOCKER_LOGIN)} > {DOCKER}"
        f" && rm -f {TREE}/released {TREE}/docker"
    )
    yield
    if desktop.showing()["open"]:
        desktop.close_launcher()
    # find rather than a glob, since the account's shell is zsh, where a glob matching nothing
    # is an error, and a test that saw its ask answered leaves none.
    desktop.as_account(f"find {ASKS} -maxdepth 1 -name '*.ask.json' -delete")


pytestmark = pytest.mark.usefixtures("asking")


def put_up(desktop: Desktop, ask: str, why: str) -> None:
    """Put an ask up as the harness does, written aside and renamed into place.

    Its command writes the digest of the value it's given into its tree, so the test sees it
    arrive, and prints the value itself, so the answer's output shows it masked. It copies
    Docker's settings as it reads them there too, first and whatever comes of it, so a test sees
    what the fence left it of them.
    """
    asked_ms = int(desktop.as_account("date +%s%3N").strip())
    command = (
        f'cat {DOCKER} > docker; printf %s "$GIVEN" | sha256sum > released && printf %s "$GIVEN"'
    )
    said = json.dumps(
        {
            "version": 1,
            "id": ask,
            "asked_ms": asked_ms,
            "session": "TESTER",
            "quest": None,
            "item": RELEASED,
            "why": why,
            "argv": ["/run/current-system/sw/bin/bash", "-c", command],
            "tree": desktop.as_account(f"realpath {TREE}").strip(),
            "given": "GIVEN",
            "minutes": 1,
        }
    )
    desktop.as_account(
        f"mkdir -p {ASKS} && printf %s {shlex.quote(said)} > {ASKS}/.{ask}.writing"
        f" && mv {ASKS}/.{ask}.writing {ASKS}/{ask}.ask.json"
    )


def answered(desktop: Desktop, ask: str, since: str) -> dict[str, object]:
    """Give an ask's answer, once the daemon has written it, or say what the shell said of it.

    `since` is a mark of the shell's journal from before the key that answers it, as say_yes
    gives, so an answer that never comes names the shell's refusal after that key, as unread or
    changed, rather than only the time it waited.
    """
    path = f"{ASKS}/{ask}.answer.json"
    # The driver's wait is paced to the host already (vm_helpers.pace_the_driver), so a release
    # slow on a busy builder isn't read as a yes that was lost. A yes the shell refused is never
    # answered, so its refusal (Launcher.qml's takenBack, "not become <key>: <why>") ends the
    # wait too, rather than the whole paced wait passing first. Only a refusal with its why
    # ends it: the bare "not become <key>" says the answer is late, not refused, and a slow
    # release must still be waited out.
    refused = (
        f"journalctl --user -u quickshell --no-pager -o cat --after-cursor={shlex.quote(since)}"
        f" | grep -qF {shlex.quote(f'not become ask:{ask}: ')}"
    )
    try:
        desktop.machine.wait_until_succeeds(
            desktop.in_session(f"test -e {path} || {refused}"), timeout=RELEASING
        )
        desktop.as_account(f"test -e {path}")
    except AssertionError as unanswered:
        # The wait ended early on a refusal, or ran out: said apart, so a refusal in about a
        # second isn't read as a release too slow for the wait.
        how = (
            "was refused by the shell"
            if desktop.machine.execute(desktop.in_session(refused))[0] == 0
            else f"wasn't answered within {RELEASING.total_seconds():.0f} s, paced to the host"
        )
        # A diagnosis never raises, so a shell too hung to answer leaves this failure standing
        # rather than a timeout of its own. The launcher's showings, each a whole state naming
        # the ask, would bury the refusal, so they're left out; its other reports stay, since
        # the refusal is one (Launcher.qml's becameNot says "not become ask:..."), and so does
        # any error or warning, a throw in Asks among them. A journal that can't be read says
        # so rather than reading as a shell that said nothing.
        said = desktop.diagnosis(
            "said=$(journalctl --user -u quickshell --no-pager -o cat"
            f" --after-cursor={shlex.quote(since)}) || echo 'the journal could not be read'; "
            "printf '%s\\n' \"$said\" | grep -avF 'report[showing '"
            f" | grep -aE {shlex.quote(f'ask:{ask}|Error|WARN|warn')} || true"
        )
        message = f"the ask {how}; the shell said of it: {said.strip() or 'nothing'}"
        raise AssertionError(message) from unanswered
    answer: dict[str, object] = json.loads(desktop.as_account(f"cat {path}"))
    return answer


def selects(shown: dict[str, object], why: str) -> bool:
    """Say whether the launcher's selected line is the ask with this why."""
    selected = shown["selected"] or {}
    assert isinstance(selected, dict), f"the selected line isn't a row: {selected!r}"
    return bool(selected.get("drawer", {}).get("body") == why)


def asks_open_on(desktop: Desktop, ask: str, why: str) -> None:
    """Open the launcher on Asks from outside, the ask's line selected, or say what became of it.

    Any process running as Joel may open it so, which times no line until a key of his moves.
    """
    desktop.as_account("qs ipc call launcher collection asks")
    desktop.launcher_ready()
    selected_or_told(desktop, ask, why)


def selected_or_told(desktop: Desktop, ask: str, why: str) -> None:
    """Wait for the ask's line to be selected, or say what became of the ask."""
    try:
        desktop.launcher_until(lambda shown: selects(shown, why))
    except AssertionError as unselected:
        answer = desktop.as_account(f"cat {ASKS}/{ask}.answer.json 2>/dev/null || true")
        message = f"the ask's line was never selected; its answer: {answer or 'none'}"
        raise AssertionError(message) from unselected


def say_yes(desktop: Desktop, *, unmoved: bool = False) -> str:
    """Press Return twice on the selected line, as Joel says yes: the first arms it.

    Gives the shell's journal's mark from just before the second, the yes. Unmoved, the first
    Return is asserted to have left Asks' line untimed, so a refusal can't rest on a frame that
    came too late to time it.
    """
    taken = desktop.showing()["taken"]
    desktop.machine.send_key("ret")
    # The launcher arms as it takes the Return, and Asks reads it a turn
    # later, so the wait holds until Asks has read it too. What the last
    # Return did outlives its opening, and nothing was unread before this
    # one, so the count taken is what says the state is this Return's.
    desktop.launcher_until(
        lambda shown: (
            shown["taken"] > taken
            and shown["returned"].get("act") == "armed"
            and shown["asksUnread"] == 0
        )
    )
    if unmoved:
        armed = desktop.showing()["asksArmed"]
        assert armed is False, f"a Return timed the line: asksArmed {armed!r}"
    time.sleep(PAST_THE_READING)
    since = desktop.mark()
    desktop.machine.send_key("ret")
    return since


def refused_unread(desktop: Desktop, ask: str, since: str) -> None:
    """Assert the ask's yes had no time shown, so the launcher refused it as unread.

    A yes refused as unread is no answer, so the ask waits on for one that's read: the shell
    says why it didn't become, and no answer is written nor anything run.
    """
    desktop.reported(
        f"not become ask:{ask}: ",
        lambda why: why == "press Escape, then j or k on it, and read it before you release it",
        since,
    )
    desktop.as_account(f"test -e {ASKS}/{ask}.ask.json && ! test -e {ASKS}/{ask}.answer.json")
    desktop.as_account(f"! test -e {TREE}/released")


def refuse_on(desktop: Desktop, why: str) -> None:
    """Press r on the ask's line, as Joel does: in normal, since on the find it's typed."""
    desktop.machine.send_key("esc")
    desktop.launcher_until(lambda shown: shown["mode"] == "normal" and selects(shown, why))
    desktop.machine.send_chars("r")


def read_nowhere(desktop: Desktop) -> None:
    """Assert the value is in no journal, the system's or any account's, and no file of the tree.

    The journal is flushed first, so what the daemon said just now is read too.
    """
    desktop.machine.succeed("journalctl --sync")
    found = desktop.machine.succeed(
        f"journalctl --no-pager -o export | grep -a -c -F {shlex.quote(STAND_IN)} || true"
    )
    assert found.strip() == "0", f"the journal holds the value {found.strip()} times"
    desktop.as_account(f"! grep -r -a -q -F {shlex.quote(STAND_IN)} {TREE}")


def test_joels_yes_releases_the_value_into_the_one_command(desktop: Desktop) -> None:
    """Joel's yes, Return twice on the ask's line, releases the value into its command alone.

    Bubblewrap itself takes the settings saying nothing bound over Docker's, and the command
    reads those rather than the login.
    """
    ask = "0123456789abcdef0123456789abcdef"
    why = "To fire the kiln."
    put_up(desktop, ask, why)
    asks_open_on(desktop, ask, why)
    # A move of his over the rows times the line, though there's nowhere to move to; on the
    # find, where the launcher opens, an arrow could be a terminal's.
    # Asks reads keys only over passwords; elsewhere asksUnread is null, and the waits below
    # would order nothing, so that's said here rather than left to a timeout.
    assert isinstance(desktop.showing()["asksUnread"], int), "Asks isn't reading the keys"
    before_escape = desktop.showing()["taken"]
    desktop.machine.send_key("esc")
    # The Escape is seen read by Asks alone too, since read with the j it resets the line: taken,
    # then read, as none is left unread only once it's been taken.
    desktop.launcher_until(
        lambda shown: (
            shown["mode"] == "normal"
            and selects(shown, why)
            and shown["taken"] > before_escape
            and shown["asksUnread"] == 0
        )
    )
    # A j not read leaves the line untimed and the yes refused, so the release below is what
    # proves it was. It's seen read by Asks before Return goes, since keys read in one turn are
    # read together, and a move read with the Return after it times nothing
    # (secret-asks/Shown.js's keyed): sent ten milliseconds apart, a busy shell read them so in
    # 3 of 54 runs. Asks reads a key a turn after the launcher takes it, so the count taken
    # alone would order the j before the Return only as Qt happens to order its events.
    taken = desktop.showing()["taken"]
    desktop.machine.send_chars("j")
    # And a frame has drawn the line it armed, from which its time runs: a yes before that
    # frame is refused as unread too, as niri presents it a turn or more later.
    desktop.launcher_until(
        lambda shown: (
            shown["taken"] > taken
            and shown["asksUnread"] == 0
            and shown["asksNoted"] is True
            # Seen True once his move arms it, so the agents' case reading it False shows a
            # field that can be either.
            and shown["asksArmed"] is True
        )
    )
    since = say_yes(desktop)
    answer = answered(desktop, ask, since)
    assert (answer["state"], answer["exit"]) == ("ran", 0), answer
    given = desktop.as_account(f"cat {TREE}/released").split()[0]
    assert given == hashlib.sha256(STAND_IN.encode()).hexdigest(), "the command wasn't given it"
    docker = desktop.as_account(f"cat {TREE}/docker").strip()
    assert docker == EMPTIED, f"the command read Docker's settings as {docker!r}"
    assert answer["output"], f"the command's output isn't in its answer: {answer}"
    assert STAND_IN not in json.dumps(answer), answer
    read_nowhere(desktop)


def test_an_asks_opened_from_outside_takes_no_yes_without_a_move(desktop: Desktop) -> None:
    """Asks opened from outside, its line shown past a yes's least time, refuses two Returns.

    His Returns might be meant for a window it took the keys from, so only a move of his times
    the line.
    """
    ask = "3123456789abcdef0123456789abcdef"
    why = "To wind the clock."
    put_up(desktop, ask, why)
    asks_open_on(desktop, ask, why)
    time.sleep(PAST_THE_READING)
    refused_unread(desktop, ask, say_yes(desktop, unmoved=True))


def test_r_refuses_an_ask(desktop: Desktop) -> None:
    """R on an ask's line refuses it, releasing nothing, and a Return on it then closes."""
    ask = "1123456789abcdef0123456789abcdef"
    why = "To glaze the pots."
    put_up(desktop, ask, why)
    asks_open_on(desktop, ask, why)
    pressed = desktop.mark()
    refuse_on(desktop, why)
    answer = answered(desktop, ask, pressed)
    assert (answer["state"], answer["why"]) == ("refused", "refused by Joel"), answer
    desktop.as_account(f"! test -e {TREE}/released")
    # Return on the line once answered only closes, as on any row that only says something,
    # rather than closing by a Return that failed. It waits for the line to read refused, since
    # until then it's held as it was, waiting, where Return arms the yes. Its side leads with
    # what came of it, whatever follows.
    desktop.launcher_until(
        lambda shown: (
            shown["mode"] == "normal"
            and selects(shown, why)
            and shown["selected"]["side"].startswith("refused")
        )
    )
    since = desktop.mark()
    desktop.machine.send_key("ret")
    desktop.launcher_until(lambda shown: not shown["open"])
    # A throw is written in the same turn as the close, but reaches the
    # journal through a stream, so it's synced before it's read; a journal
    # that can't be read fails rather than passing for a clean one. Each
    # read is paced, so a busy builder fails this step by name.
    desktop.machine.succeed("journalctl --sync", timeout=60)
    said = desktop.as_account(
        f"journalctl --user -u quickshell --no-pager -o cat --after-cursor={shlex.quote(since)}"
    )
    # Any error QML writes, not only the one this guards, as Quickshell
    # writes one: "WARN scene: @Launcher.qml[<line>:-1]: TypeError: ...".
    thrown = re.search(r"\b\w*Error: ", said)
    assert thrown is None, f"a Return on the refused line threw: {said}"


def walked_yes_refused(desktop: Desktop) -> None:
    """Walk a yes to the one ask through the launcher's IPC, and hold that the walk is told no."""
    walked = json.dumps({"steps": ["Passwords", "Asks", RELEASED, "Release It"], "sure": True})
    said = desktop.as_account(f"qs ipc call launcher doing {shlex.quote(walked)}")
    answer = json.loads(said)
    assert "missing" not in answer, f"the walk found no Release It: {said}"
    # The agent that walked is told no, so it doesn't wait out the ask.
    assert "done" not in answer, f"the walk was answered done: {said}"
    assert answer.get("refused") == "not without your own key press", (
        f"the walk wasn't told why: {said}"
    )


def test_a_yes_walked_through_the_ipc_releases_nothing(desktop: Desktop) -> None:
    """A yes walked through the launcher's IPC, as any process running as Joel may, is withheld.

    Only his own key press on the drawn line grants an ask, so the ask still waits after it. The
    line stays drawn past the time a yes needs, so only the walk's being no key press of his
    withholds it. Why is the walk's answer alone: none of it waits for his next opening, shut
    on with no key as a program would shut it, nor walked again shut, where a notice would
    let any program put one on his screen (a council, 2026-12-10).
    """
    ask = "2123456789abcdef0123456789abcdef"
    why = "To light the forge."
    put_up(desktop, ask, why)
    asks_open_on(desktop, ask, why)
    time.sleep(PAST_THE_READING)
    waited = desktop.showing()["toldWaiting"]
    since = desktop.mark()
    walked_yes_refused(desktop)
    desktop.as_account("qs ipc call launcher toggle")
    desktop.launcher_until(lambda shown: not shown["open"])
    walked_yes_refused(desktop)
    shut = desktop.showing()
    assert not shut["open"], f"a walk's yes withheld opened the launcher: {shut['held']}"
    assert shut["toldWaiting"] == waited, (
        f"a walk's yes withheld, shut on with no key and walked again shut, left its why for"
        f" his next opening: {shut['toldWaiting']} wait where {waited} did"
    )
    # The shell's own line, so the withholding was the shell's, not the daemon's.
    desktop.machine.wait_until_succeeds(
        desktop.in_session(
            f"journalctl --user -u quickshell --no-pager -o cat --after-cursor={shlex.quote(since)}"
            " | grep -qF '\"verb:release\" withheld: '"
        ),
        timeout=dt.timedelta(seconds=30),
    )
    desktop.as_account(f"test -e {ASKS}/{ask}.ask.json && ! test -e {ASKS}/{ask}.answer.json")
    desktop.as_account(f"! test -e {TREE}/released")


def outside_onto_asks(desktop: Desktop, way: str) -> None:
    """Open Asks as an agent may, by the catalogue's run or a terminal's walk."""
    if way == "run":
        entries = json.loads(desktop.as_account("qs ipc call launcher list"))
        found = [e["id"] for e in entries if e["words"] == "Asks" and e["in"] == "Passwords"]
        assert len(found) == 1, f"the catalogue lists Asks {len(found)} times"
        said = desktop.as_account(f"qs ipc call launcher run {shlex.quote(found[0])}")
    else:
        walked = json.dumps({"steps": ["Passwords", "Asks"]})
        said = desktop.as_account(f"qs ipc call launcher doing {shlex.quote(walked)}")
    assert json.loads(said).get("done") is True, f"the {way} didn't open Asks: {said}"


@pytest.mark.parametrize("way", ["run", "doing"])
def test_an_agents_ask_after_his_escape_leaves_his_move_untimed(desktop: Desktop, way: str) -> None:
    """An agent's run or walk onto Asks after Joel's Escape leaves his next j untimed.

    Either may land the selection on a line he never chose, so his move counts only after an
    Escape of his own that comes after it: two Returns after the j release nothing.
    """
    mark = "1" if way == "run" else "2"
    ask = f"4{mark}23456789abcdef0123456789abcdef"
    why = f"To bank the fire, by {way}."
    # An older ask beneath, waiting, so his move goes off the line and back over waiting asks
    # alone, whatever lines earlier tests left answered further down.
    beneath = f"4{mark}13456789abcdef0123456789abcdef"
    put_up(desktop, beneath, f"To rake the ash, by {way}.")
    put_up(desktop, ask, why)
    asks_open_on(desktop, ask, why)
    # As in the yes case, so a shell where Asks reads no keys fails by name, not by timeout.
    assert isinstance(desktop.showing()["asksUnread"], int), "Asks isn't reading the keys"
    before_escape = desktop.showing()["taken"]
    desktop.machine.send_key("esc")
    # Read by Asks before the agent's opening, so the opening is what
    # must reset his Escape, rather than coming first and leaving nothing
    # for the reset to undo.
    desktop.launcher_until(
        lambda shown: (
            shown["mode"] == "normal"
            and selects(shown, why)
            and shown["taken"] > before_escape
            and shown["asksUnread"] == 0
        )
    )
    outside_onto_asks(desktop, way)
    # Still normal, so the j and k below move over the rows rather than type into the find.
    desktop.launcher_until(lambda shown: shown["mode"] == "normal" and selects(shown, why))
    desktop.machine.send_chars("j")
    # Read by Asks before the k, so the two aren't read in one turn, where a move read with a
    # key after it resets rather than arms.
    desktop.launcher_until(lambda shown: not selects(shown, why) and shown["asksUnread"] == 0)
    desktop.machine.send_chars("k")
    # Read by Asks too, so the refusal below is for the agent's opening, not a k still unread.
    desktop.launcher_until(lambda shown: selects(shown, why) and shown["asksUnread"] == 0)
    # Past the reading, so a move wrongly taken as his would have timed the line long enough.
    time.sleep(PAST_THE_READING)
    # Nothing armed: Asks arms as it reads a key, owing nothing to a frame, so a move wrongly
    # taken as his fails here by its own name however late the screen draws, rather than
    # passing below on a refusal its frame came too late to stop.
    assert desktop.showing()["asksArmed"] is False, "the agent's opening let his move arm the line"
    refused_unread(desktop, ask, say_yes(desktop, unmoved=True))


def scene_warnings(desktop: Desktop) -> str:
    """Give each warning Quickshell's scene gave, one a line, or nothing.

    A binding that throws or assigns the wrong type only warns, and only once a surface draws
    it. This belongs in desktop_session.py with the other areas' copies, which wait to move
    there (tests/rules/every-test-function-lives-once-waiting/).
    """
    return desktop.as_account(
        "journalctl --user -u quickshell --no-pager -o cat | grep -a -E 'WARN[^ ]* scene' || true"
    ).strip()


def test_quickshell_warned_of_nothing_it_drew_all_along(desktop: Desktop) -> None:
    """Quickshell warned of nothing it drew all along.

    Quickshell warns of a scene only once a surface draws it, so this comes last.
    """
    warned = scene_warnings(desktop)
    assert warned == "", f"Quickshell warned of a scene: {warned}"
