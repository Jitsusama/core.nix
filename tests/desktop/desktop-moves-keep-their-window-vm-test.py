"""The desktop test's moves keep their window area.

A session the launcher holds moves into pi's host in its own window, as the harness moves one
(its mesh-workflow's in-place.ts and scripts/host-join.ts): pi ends naming the join, the join
names the host's viewer, or plain pi when the host won't take it, and each is a start of the
same holder on the same terminal. A viewer whose host releases the session ends as attach does
then, and what runs in the window carries on as plain pi, as the rollback asks; a viewer its
host refuses carries on as the join, which attaches again in that window. Joel was told
the windows stay where they are (OSPHT4, 11 November), so the window keeps its id, workspace,
column and size, takes no focus, never changes on his screen, and loses none of his keys; the
node gives the session that window, so the launcher opens no second viewer and Go To goes to
it, as Go To the Session does from a cell's landing in Agents. The programs are
tests/stand-ins/pi-stand-in.sh, whose in-place modes stand in for pi, the join and the viewer;
how the real pi goes quiet and the real join decides are proven in the harness's own tests.

tests/desktop/desktop.nix runs this through pytest inside the driver (tests/lib/vm_pytest.py), and
its opening comment says what the test proves. Every test asks for the desktop, started once a run
(desktop_session.py), and waits at its start for what it needs, so any test runs alone.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
import tarfile
import time
from typing import TYPE_CHECKING, Any

import desktop_session
from desktop_session import (
    INBOX,
    PI_PRESENCE,
    PI_WINDOW,
    SHELL_STARTS,
    STARTING,
    focus_given,
    watch_the_focus,
    window_box,
)
from PIL import Image, ImageChops

if TYPE_CHECKING:
    from desktop_session import Desktop, Json

# Where the move's frames are recorded, what the recorder says, and the frames taken out.
RECORDING = "/run/user/1000/move.mkv"
RECORDED = "/run/user/1000/move.log"
FRAMES = "/run/user/1000/move-frames"
# How much lighter or darker a recorded pixel may be than the same pixel still, from the
# encoder alone, and the share of a window's pixels past it (one in this many) that is a change
# Joel would see, as desktop-launcher-finds-sessions judges a spawn's.
ENCODER_NOISE = 40
CHANGED_SHARE = 500
# Where the realm's holds keep their records, the realm being the one tests/desktop/desktop.nix
# gives.
HOLDS = "$XDG_RUNTIME_DIR/mycelium/harbour.held"
# How long a step of the move may take on a loaded builder.
STEP = dt.timedelta(seconds=60)
# The words Joel types on past the window's last start, so keys typed into it are seen too.
TYPED_PAST = 20
# Where the agents daemon listens, as the shell asks it.
AGENTS = "$XDG_RUNTIME_DIR/daemons/agents.sock"


def test_a_session_moving_into_its_host_keeps_its_window_and_every_key(
    desktop: Desktop,
) -> None:
    """A held session moves into its host in its window, and Go To goes to that window.

    The launcher kept the window's place first, as the cutover asks it, and the session runs
    hosted once it moves, which is when a viewer would open there; none does, since the node
    says the window is the session's.
    """
    machine = desktop.machine
    session = "01d1-moves"
    try:
        window = opened_held(desktop, session)
        before = go_to_from_elsewhere(desktop, session, window["id"])
        box, watching = watched_while_typing(desktop, session, window["id"])
        kept = desktop.as_account(f"qs ipc call sessions keepPlace {session}").strip()
        assert kept != "", "the launcher kept no place"
        moved_to_the_join(desktop, session)
        # The join sets no mode, so a key typed while it waits shows wherever the
        # terminal echoes as it begins. How long it waits is the builder's: the frames
        # alone passed where it was quick, so what its stand-in wrote down is read.
        echoes = desktop.machine.succeed(
            desktop.in_session(f"cat $XDG_RUNTIME_DIR/join-echo-{session}")
        ).strip()
        assert echoes == "-echo", f"the join began on a terminal that echoes: {echoes!r}"
        # setsid -f returns before its fork runs, so the pid is looked for
        # under a deadline: on a loaded builder a fixed pause can miss it.
        sleeper = desktop.as_account(
            "setsid -f sleep 601 > /dev/null 2>&1;"
            " timeout 10 sh -c \"until pgrep -n -f 'sleep 60[1]'; do sleep 0.1; done\""
        ).strip()
        says_hosted(desktop, session, int(sleeper))
        desktop.as_account(f"touch ~/hosted-{session}")
        started_as(desktop, session, "attach")
        typed_past(desktop, session)
        changed = frames_changed(desktop, box)
        typed = typed_by(desktop, session)
        assert typed == [f"w{n}" for n in range(1, len(typed) + 1)], typed
        assert_unmoved(desktop, window, watching)
        assert changed == [], f"the window Joel types in changed in frames {changed}"
        assert programs_for(desktop, session) == 1, "more than one program runs for it"
        # The node gives the hosted session the window its hold is in.
        row = node_row(desktop, session)
        assert row.get("held") == holding(desktop, session), row
        assert row.get("window") is not None, row
        after = go_to_from_elsewhere(desktop, session, window["id"])
        viewers = [one for one in desktop.windows() if one["app_id"] == f"pi-hosted.{session}"]
        assert viewers == [], f"a second window opened for the session: {viewers}"
        machine.log(f"Go To took {before:.2f} s before the move and {after:.2f} s after")
    finally:
        cleaned(desktop, session)


def test_a_session_its_host_wont_take_carries_on_as_plain_pi_in_its_window(
    desktop: Desktop,
) -> None:
    """A move the host refuses ends in plain pi on the session's log, in the same window.

    Only that one program runs for the session then, so its log has one writer.
    """
    session = "01d1-refused"
    try:
        window = opened_held(desktop, session)
        box, watching = watched_while_typing(desktop, session, window["id"])
        moved_to_the_join(desktop, session)
        desktop.as_account(f"touch ~/refused-{session}")
        started_as(desktop, session, "again")
        typed_past(desktop, session)
        changed = frames_changed(desktop, box)
        typed = typed_by(desktop, session)
        assert typed == [f"w{n}" for n in range(1, len(typed) + 1)], typed
        assert_unmoved(desktop, window, watching)
        assert changed == [], f"the window Joel types in changed in frames {changed}"
        assert programs_for(desktop, session) == 1, "more than one program runs for it"
    finally:
        cleaned(desktop, session)


def test_a_session_its_host_releases_carries_on_as_plain_pi_in_its_window(
    desktop: Desktop,
) -> None:
    """A hosted session the host lets go of carries on as plain pi on its log, in its window.

    Its viewer ends as attach does on a release, with 3, and only then does what runs in the
    window start the join again, which names plain pi: one program for the session, and no
    window opened or closed, as plan item 11's rollback needs of every window Joel placed.
    """
    session = "01d1-released"
    try:
        window = opened_held(desktop, session)
        moved_to_the_join(desktop, session)
        desktop.as_account(f"touch ~/hosted-{session}")
        started_as(desktop, session, "attach")
        box, watching = watched_while_typing(desktop, session, window["id"])
        desktop.as_account(f"touch ~/released-{session}")
        started_as(desktop, session, "again")
        typed_past(desktop, session)
        changed = frames_changed(desktop, box)
        typed = typed_by(desktop, session)
        assert typed == [f"w{n}" for n in range(1, len(typed) + 1)], typed
        assert_unmoved(desktop, window, watching)
        assert changed == [], f"the window Joel types in changed in frames {changed}"
        assert programs_for(desktop, session) == 1, "more than one program runs for it"
        record = json.loads(desktop.as_account(f"cat {HOLDS}/{holding(desktop, session)}.json"))
        assert record["command"][:2] == ["pi", "--session"], record
    finally:
        cleaned(desktop, session)


def test_a_session_whose_attach_its_host_refuses_keeps_its_window(desktop: Desktop) -> None:
    """A viewer the host refuses, as QCXZEB's was on 11 November, leaves its window standing.

    What runs in the window starts the join again, which says so in a line, so the frame
    changes there, and attaches once more; the window stays where it sat, and every key reaches
    the viewer that took over.
    """
    session = "01d1-refused-attach"
    try:
        window = opened_held(desktop, session)
        _, watching = watched_while_typing(desktop, session, window["id"])
        moved_to_the_join(desktop, session)
        desktop.as_account(f"touch ~/refuse-attach-{session} ~/hosted-{session}")
        started_as(desktop, session, "attach")
        typed_past(desktop, session)
        assert desktop.as_account(f"cat ~/refusals-{session}").split() == ["refused"]
        typed = typed_by(desktop, session)
        assert typed == [f"w{n}" for n in range(1, len(typed) + 1)], typed
        assert_unmoved(desktop, window, watching)
        assert programs_for(desktop, session) == 1, "more than one program runs for it"
    finally:
        cleaned(desktop, session)
        desktop.as_account(f"rm -f ~/refusals-{session} ~/refuse-attach-{session}")


def test_go_to_the_session_under_a_landing_raises_its_cells_own_window(desktop: Desktop) -> None:
    """Go To the Session, under a landing in Landed, raises its cell's own window and closes."""
    # Landed lists the act only where the cell that landed has a window to go to (Agents.qml's
    # windowedOf), which the node alone gives a cell and no check outside a machine runs, so
    # only here is it pressed: a landing's other acts are pressed on niri. The landing names
    # no link, so nothing else leads its step, and it landed a minute ago, so Landed lists it
    # among today's.
    landed = "Moor the Skiff at the Quay"
    at = (dt.datetime.now(dt.UTC) - dt.timedelta(minutes=1)).isoformat()
    told = {"session": "01a1face-test", "addresses": ["TESTQA"], "state": "listening"}
    desktop.pi_session()
    try:
        desktop.presence_says(
            {**told, "landings": [{"at": at, "ref": "core.nix#2150", "what": landed}]}
        )
        # He is in another window, so the cell's is raised by the press and by nothing else.
        other = desktop.window_titled("Elsewhere")["id"]
        desktop.as_account(f"niri msg action focus-window --id {other}")
        desktop.in_agents()
        desktop.down_to("Landed")
        desktop.step_in()
        desktop.launcher_until(lambda shown: landed in shown["rows"])
        desktop.down_to(landed)
        desktop.follow()
        desktop.launcher_until(lambda shown: "Go To the Session" in shown["rows"])
        desktop.down_to("Go To the Session")
        desktop.machine.send_key("ret")
        desktop.launcher_until(lambda shown: not shown["open"])
        desktop_session.retry(
            lambda _: (
                json.loads(desktop.as_account("niri msg --json focused-window"))["title"]
                == PI_WINDOW
            ),
            timeout=dt.timedelta(seconds=30),
        )
    finally:
        # The cell's record as every other test finds it, with no landing.
        desktop.pi_session()


def test_an_answer_given_a_session_while_it_moves_outlasts_a_start_of_the_agents_daemon(
    desktop: Desktop,
) -> None:
    """An answer he gave a session nothing hears is kept past a start of the agents daemon.

    A session moving is unheard for as long as the move takes, and what he answers it then
    is owed it once it is back. The daemon hands his answers to its service manager as a
    sealed memory file, and is handed them back when started again
    (modules/agents/src/wants/kept/owed.rs), which only a real manager shows. Held in the
    daemon's memory alone, each start lost them, and the ask came back to his list saying he
    had answered before. The answer is said over the daemon's socket, as the shell says a
    pick: what is held here is the daemon's keep and its unit, the launcher's keys being the
    rows' cases'.
    """
    desktop.pi_session()
    desktop.as_account(f"mkdir -p {INBOX} && find {INBOX} -name '*.json' -delete")
    since = desktop.machine.succeed("date -u +%Y-%m-%dT%H:%M:%SZ").strip()
    choices = [
        {"value": "north", "label": "The North Berth"},
        {"value": "south", "label": "The South Berth"},
    ]
    ask = {"question": "Which berth?", "choices": choices, "allowOther": False}
    wants = {"kind": "question", "since": since, "said": "Which berth?", "ask": ask}
    asking = {"addresses": ["TESTQA"], "busy": False, "wants": wants}
    stored = "systemctl --user show agents.service --property=NFileDescriptorStore --value"
    try:
        desktop.presence_says(asking)
        desktop_session.retry(lambda _: bool(wants_of(desktop, "TESTQA")), timeout=STEP)
        # The want's name is the daemon's to say: its kind and since when, as it writes a time.
        served = wants_of(desktop, "TESTQA")[0]
        want = (served.get("answers") or {}).get("want")
        assert want, f"the daemon names no want of its ask to answer: {served}"
        # Its session goes unheard: nothing says a presence under its address.
        desktop.as_account(f"rm {PI_PRESENCE}/testqa.json")
        desktop_session.retry(
            lambda _: [one.get("unheard") for one in wants_of(desktop, "TESTQA")] == [True],
            timeout=STEP,
        )
        pick = {"ask": "answer", "address": "TESTQA", "want": want}
        answered = agents_answer(desktop, {**pick, "value": "north"})
        assert answered.get("kept") == "TESTQA", f"his answer wasn't kept: {answered}"
        desktop_session.retry(lambda _: not wants_of(desktop, "TESTQA"), timeout=STEP)
        desktop_session.retry(lambda _: desktop.as_account(stored).strip() == "1", timeout=STEP)
        before = desktop.as_account("date '+%Y-%m-%d %H:%M:%S'").strip()
        desktop.as_account("systemctl --user restart agents.service")
        # The daemon reads what it kept before it listens, so any answer of it comes after.
        again = wants_of(desktop, "TESTQA")
        journal = desktop.as_account(
            f"journalctl --user --unit=agents --since {shlex.quote(before)} --no-pager --output=cat"
        )
        said = [line for line in journal.splitlines() if "his answer" in line]
        assert not said, f"the daemon started again said of his answers: {said}"
        assert not again, f"the ask he answered stood on his list again past the start: {again}"
        held = desktop.as_account(stored).strip()
        assert held == "1", f"the manager holds {held} descriptors of the daemon's, not his answers"
        # Its session back, saying the ask again, is given the answer he gave before the start.
        desktop.presence_says(asking)
        desktop.machine.wait_until_succeeds(
            desktop.in_session(f'cat {INBOX}/*.json | grep -q \'"value":"north"\''),
            timeout=STARTING,
        )
        steer = json.loads(desktop.as_account(f"cat {INBOX}/*.json"))
        given = (steer.get("act"), steer.get("value"), steer.get("want"))
        assert given == ("answer", "north", want), f"it was given {steer}"
    finally:
        desktop.as_account(f"find {INBOX} -name '*.json' -delete")
        desktop.pi_session()


def agents_answer(desktop: Desktop, ask: Json) -> Json:
    """Ask the agents daemon one thing over its socket, as the shell does, and give its answer."""
    lines = [json.dumps({"id": 1, "ask": "hello"}), json.dumps({**ask, "id": 2})]
    said = desktop.as_account(
        f"printf '%s\\n' {' '.join(shlex.quote(line) for line in lines)}"
        f" | nc -U -N -w 30 {AGENTS} | grep -m 1 -F '\"id\":2'"
    )
    answer: Json = json.loads(said)
    return answer


def wants_of(desktop: Desktop, address: str) -> list[Json]:
    """Give the want records the agents daemon serves of one address."""
    records = agents_answer(desktop, {"ask": "list", "kind": "want"}).get("records") or []
    return [one for one in records if str(one.get("address", "")).upper() == address]


def opened_held(desktop: Desktop, session: str) -> Json:
    """Reopen a session as the launcher does, held, focused, and give its window once drawn."""
    machine = desktop.machine
    folder = f"/home/jitsusama/{session}"
    desktop.as_account(
        f"touch $XDG_RUNTIME_DIR/pi-moves-in-place && mkdir -p {folder} {PI_PRESENCE}"
        f" && rm -f ~/typed-{session} ~/move-{session} ~/hosted-{session} ~/refused-{session}"
        f" ~/released-{session} $XDG_RUNTIME_DIR/moves-{session}"
    )
    handed = {"sessions": [{"id": session, "cwd": folder, "focus": True}]}
    answer = desktop.as_account(
        f"qs ipc call sessions reopen {shlex.quote(json.dumps(handed))}"
    ).strip()
    assert answer == "taken", answer
    machine.wait_until_succeeds(
        desktop.in_session(f"test -s $XDG_RUNTIME_DIR/moves-{session}"), timeout=SHELL_STARTS
    )
    machine.wait_until_succeeds(
        desktop.in_session(f"niri msg --json windows | grep -q 'pi --session {session}'"),
        timeout=STEP,
    )
    pid, wake = desktop.as_account(f"cat $XDG_RUNTIME_DIR/moves-{session}").split()
    assert wake.endswith(".wake"), f"the session's pi isn't held: {wake}"
    says(desktop, session, {"owner": owner_of(desktop, int(pid)), "wake": wake})
    # Go To goes to a session's window only once the node has joined the two.
    seen: list[dict[str, Any]] = []

    def windowed(_last: bool) -> bool:
        try:
            seen[:] = [node_row(desktop, session)]
        except AssertionError:
            # The node hasn't read the presence yet; the next look may find it.
            return False
        return bool(seen[0].get("held") and seen[0].get("window"))

    try:
        desktop_session.retry(windowed, timeout=STEP)
    except Exception as failed:
        holds = desktop.as_account(f"cat {HOLDS}/*.json || true")
        msg = f"the node never gave the session its window: {seen} with holds {holds}"
        raise AssertionError(msg) from failed
    return next(one for one in desktop.windows() if one["title"] == f"pi --session {session}")


def go_to_from_elsewhere(desktop: Desktop, session: str, window: int) -> float:
    """Go to the session from another window with the launcher's Go To, giving how long it took.

    That's from Return to niri focusing the session's window, which is the only window Go To
    may focus.
    """
    machine = desktop.machine
    titles = {one["title"] for one in desktop.windows()}
    if "Elsewhere" not in titles:
        desktop.opened("Elsewhere")
    desktop.as_account(
        f"niri msg action focus-window --id {desktop.window_titled('Elsewhere')['id']}"
    )
    desktop.as_account("qs ipc call launcher toggle")
    desktop.launcher_ready()
    desktop.type_in(session.split("-")[1], selecting=title_of(session))

    # Ctrl+] goes to where a found session lives, its cell's page in Agents, which holds what's
    # known of it and then its acts. Go To is a row there once the launcher knows its window,
    # and Return on it goes there.
    desktop.follow()

    def offers_go_to(shown: Json) -> bool:
        on_its_page = shown["held"] == ["agents", "Cells", title_of(session)]
        return on_its_page and "Go To" in shown["rows"]

    try:
        desktop.launcher_until(offers_go_to)
    except AssertionError as failed:
        msg = (
            f"the launcher offers no Go To: {desktop.showing()['rows']}"
            f" under {desktop.showing()['held']},"
            f" while the node says {node_row(desktop, session)}"
            f" and niri {desktop.as_account('niri msg --json windows')}"
        )
        raise AssertionError(msg) from failed
    desktop.down_to("Go To")
    began = time.monotonic()
    machine.send_key("ret")
    machine.wait_until_succeeds(
        desktop.in_session(f"niri msg --json focused-window | grep -q '\"id\":{window},'"),
        timeout=dt.timedelta(seconds=10),
    )
    return time.monotonic() - began


def watched_while_typing(
    desktop: Desktop, session: str, window: int
) -> tuple[tuple[int, int, int, int], Json]:
    """Focus the session's window, then watch the focus, type into it and record the screen.

    It gives where the window shows and where it sat, its workspace, column and size, as niri
    lists them before anything moves.
    """
    machine = desktop.machine
    desktop.as_account(f"niri msg action focus-window --id {window}")
    machine.wait_until_succeeds(
        desktop.in_session(f"niri msg --json focused-window | grep -q '\"id\":{window},'"),
        timeout=dt.timedelta(seconds=10),
    )
    sat = next(one for one in desktop.windows() if one["id"] == window)
    box = window_box(desktop, window)
    watch_the_focus(desktop)
    # Ten numbered words a wtype, so a key that went elsewhere leaves a gap, as in
    # desktop-launcher-finds-sessions. The count is written aside and moved into place,
    # so a read never finds it emptied.
    typing = (
        "i=0; while [ ! -e ~/typing-done ]; do"
        ' wtype "$(seq -f "w%.0f " $((i+1)) $((i+10)) | tr -d "\\n")"; i=$((i+10));'
        " echo $i > ~/typing-count.new; mv ~/typing-count.new ~/typing-count; done;"
        " wtype -k Return"
    )
    desktop.as_account(
        "rm -f ~/typing-done ~/typing-count ~/typing-count.new;"
        f" setsid sh -c {shlex.quote(typing)} > /dev/null 2>&1 &"
    )
    machine.wait_until_succeeds(
        desktop.in_session(f"[ -s ~/typed-{session} ]"), timeout=dt.timedelta(seconds=30)
    )
    # The first keys land before the typer's first count, and on a busy builder
    # typed_past reached a bare read of the count before it was written.
    machine.wait_until_succeeds(
        desktop.in_session("[ -s ~/typing-count ]"), timeout=dt.timedelta(seconds=30)
    )
    record_the_screen(desktop)
    return box, sat


def moved_to_the_join(desktop: Desktop, session: str) -> None:
    """Tell the session's pi to move, as the cutover does, and wait for its join to start."""
    desktop.as_account(f"touch ~/move-{session}")
    started_as(desktop, session, "join")
    # The hold's record names the join's command now, as the node matches it by.
    record = json.loads(desktop.as_account(f"cat {HOLDS}/{holding(desktop, session)}.json"))
    assert record["command"][:2] == ["pi", "join"], record


def started_as(desktop: Desktop, session: str, kind: str) -> None:
    """Wait until what runs for the session in its window is the stand-in for `kind`."""
    desktop.machine.wait_until_succeeds(
        desktop.in_session(f"grep -q ' {kind}$' $XDG_RUNTIME_DIR/moves-{session}"), timeout=STEP
    )


def typed_past(desktop: Desktop, session: str) -> None:
    """Type on past what started last, then stop typing and wait for every key to be kept."""
    machine = desktop.machine
    since = int(desktop.as_account("cat ~/typing-count").strip())
    machine.wait_until_succeeds(
        desktop.in_session(f"[ $(cat ~/typing-count) -ge {since + TYPED_PAST} ]"), timeout=STEP
    )
    desktop.as_account("touch ~/typing-done")
    machine.wait_until_fails("pgrep -f 'typing-don[e]'", timeout=STEP)
    last = int(desktop.as_account("cat ~/typing-count").strip())
    machine.wait_until_succeeds(
        desktop.in_session(f"grep -q 'w{last}' ~/typed-{session}"), timeout=STEP
    )


def programs_for(desktop: Desktop, session: str) -> int:
    """Count the stand-ins running for the session, its holder aside, which name pi bare."""
    # Bracketed, so the pattern doesn't match the shell running it.
    return int(desktop.as_account(f"pgrep -c -f 'bin/p[i] .*{session}' || true").strip())


def typed_by(desktop: Desktop, session: str) -> list[str]:
    """Give the words the session's programs took from its terminal, in order."""
    return desktop.as_account(f"cat ~/typed-{session}").split()


def assert_unmoved(desktop: Desktop, sat: Json, watching: Json) -> None:
    """Assert the window is where it sat, as it was, and niri focused nothing else meanwhile."""
    now = next((one for one in desktop.windows() if one["id"] == sat["id"]), None)
    assert now is not None, f"window {sat['id']} is gone: {desktop.windows()}"
    assert now["workspace_id"] == watching["workspace_id"], now
    assert (
        now["layout"]["pos_in_scrolling_layout"] == watching["layout"]["pos_in_scrolling_layout"]
    ), now
    assert now["layout"]["window_size"] == watching["layout"]["window_size"], now
    windows, workspaces = focus_given(desktop)
    assert set(windows) <= {sat["id"]}, windows
    assert set(workspaces) <= {watching["workspace_id"]}, workspaces


def holding(desktop: Desktop, session: str) -> str:
    """Give the id of the hold whose program is the session's, as its record names it."""
    records = [
        json.loads(desktop.as_account(f"cat {path}"))
        for path in desktop.as_account(f"ls {HOLDS}/*.json").split()
    ]
    ids = [
        str(record["id"])
        for record in records
        if any(session in word for word in record.get("command", []))
    ]
    assert len(ids) == 1, f"holds running {session}: {ids}"
    return ids[0]


def node_row(desktop: Desktop, session: str) -> dict[str, Any]:
    """Give the node's row for the session, as `mycelium sessions` lists it."""
    rows: list[dict[str, Any]] = []
    for line in desktop.as_account("mycelium --realm harbour sessions").splitlines():
        said = json.loads(line)
        ok = said.get("Ok", said)
        rows += ok.get("Sessions", []) if isinstance(ok, dict) else []
    found = [row for row in rows if row.get("presence", {}).get("session") == session]
    assert found, f"the node lists no {session}: {rows}"
    return found[0]


def title_of(session: str) -> str:
    """Give the title the session's presence says, as its launcher row shows it."""
    return f"Moves in place, {session.split('-')[1]}"


def owner_of(desktop: Desktop, pid: int) -> Json:
    """Give a presence's owner for a process, as pi writes its own."""
    ticks = desktop.as_account(f"awk '{{sub(/.*\\) /, \"\"); print $20}}' /proc/{pid}/stat")
    return {
        "pid": pid,
        "bootId": desktop.as_account("cat /proc/sys/kernel/random/boot_id").strip(),
        "startTicks": int(ticks),
        "startedAt": int(desktop.as_account("date +%s%3N")),
    }


def says(desktop: Desktop, session: str, said: Json) -> None:
    """Replace the session's presence with this, by rename, as pi does."""
    whole = {
        "session": session,
        "addresses": [session.split("-")[1].upper()],
        "title": title_of(session),
        "at": dt.datetime.now(dt.UTC).isoformat(),
        **said,
    }
    name = shlex.quote(json.dumps(whole))
    desktop.as_account(
        f"echo {name} > {PI_PRESENCE}/.{session} && mv {PI_PRESENCE}/.{session}"
        f" {PI_PRESENCE}/{session}.json"
    )


def says_hosted(desktop: Desktop, session: str, host: int) -> None:
    """Say the session runs in the realm's attended host, as the host's presence for it does."""
    says(
        desktop,
        session,
        {
            "owner": owner_of(desktop, host),
            "hosted": {"host": "harbour-attended", "conversation": session},
        },
    )


def cleaned(desktop: Desktop, session: str) -> None:
    """Stop the typing, the recorder and the session's programs, and take away what they left.

    The launcher closes too, so a test failing with it open fails alone.
    """
    machine = desktop.machine
    desktop.launcher_left_closed()
    # A typer looks for typing-done only between its runs of ten words, so it is
    # waited out before the session's programs go, or its last keys and Return land
    # in whatever takes the focus, and before the file goes, or it types on into the
    # next test. One that never stops is killed, so only this test fails.
    desktop.as_account("touch ~/typing-done")
    try:
        machine.wait_until_fails("pgrep -f 'typing-don[e]'", timeout=STEP)
    except Exception:
        desktop.as_account("pkill -f 'typing-don[e]'; true")
        raise
    desktop.as_account(
        f"touch ~/move-{session} ~/refused-{session} ~/released-{session};"
        " pkill -f 'event-strea[m]';"
        " pkill -INT -x wf-recorder; pkill -f 'sleep 60[1]';"
        # Bracketed, so the pattern doesn't match the shell running it.
        f" pkill -f '[p]i .*{session}'; rm -f $XDG_RUNTIME_DIR/pi-moves-in-place"
        f" {PI_PRESENCE}/{session}.json $XDG_RUNTIME_DIR/moves-{session}; true"
    )
    desktop.as_account(
        f"rm -rf ~/{session} ~/typed-{session} ~/move-{session} ~/hosted-{session}"
        f" ~/released-{session} ~/refused-{session} ~/typing-done ~/typing-count"
        " ~/typing-count.new ~/focus-events"
    )


def record_the_screen(desktop: Desktop) -> None:
    """Record every frame of the focused screen from now on, for frames_changed to read."""
    output = (
        'niri msg --json focused-output | grep -o \'"name":"[^"]*"\' | head -1 | cut -d\'"\' -f4'
    )
    # Every frame, damaged or not (-D), so a still window is a run of equal frames.
    desktop.as_account(
        f'rm -f {RECORDING}; setsid -f wf-recorder -y -D --output "$({output})"'
        f" --file {RECORDING} </dev/null >{RECORDED} 2>&1"
    )
    began, _ = desktop.machine.execute(
        f"timeout 20 sh -c 'until grep -q \"selected region\" {RECORDED}; do sleep 0.1; done'"
    )
    assert began == 0, f"wf-recorder never began: {desktop.machine.execute(f'cat {RECORDED}')[1]}"


def frames_changed(desktop: Desktop, box: tuple[int, int, int, int]) -> list[int]:
    """Stop recording, and give each frame in which the box differs from the first.

    A frame differs where over a five-hundredth of its pixels are lighter or darker by more
    than the encoder's own noise. The first that does is kept beside the test's output.
    """
    machine = desktop.machine
    machine.succeed("pkill -INT -x wf-recorder")
    machine.wait_until_fails("pgrep -x wf-recorder", timeout=dt.timedelta(seconds=30))
    x, y, width, height = box
    ffmpeg = f"{desktop.values['ffmpeg_headless']}/bin/ffmpeg -v error"
    machine.succeed(
        f"rm -rf {FRAMES} && mkdir -p {FRAMES} && {ffmpeg} -i {RECORDING}"
        f" -vf crop={width}:{height}:{x}:{y},fps=30 {FRAMES}/%05d.png"
        f" && tar -C {FRAMES} -cf {FRAMES}.tar ."
    )
    machine.copy_from_machine(f"{FRAMES}.tar")
    kept = machine.out_dir / "move-frames.tar"
    frames = []
    with tarfile.open(kept) as tar:
        for member in sorted(tar.getmembers(), key=lambda member: member.name):
            read = tar.extractfile(member)
            if read is not None:
                frames.append(Image.open(read).convert("L"))
    kept.unlink()
    assert len(frames) > 1, f"the recording held {len(frames)} frames"
    changed: list[int] = []
    for at, frame in enumerate(frames):
        apart = ImageChops.difference(frame, frames[0]).point(
            lambda light: 255 * (light > ENCODER_NOISE)
        )
        if sum(apart.histogram()[255:]) * CHANGED_SHARE > frame.width * frame.height:
            if not changed:
                frame.save(machine.out_dir / "move-changed.png")
            changed.append(at)
    return changed
