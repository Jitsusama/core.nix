pragma ComponentBehavior: Bound
// Settles sessions reopened while the monitor was gone under Sessions
// (modules/quickshell/Sessions.qml), with niri stood in
// (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml): the laptop's
// screen with Joel's window on its one workspace, and the monitor back with
// its two. The first session is moved back to the monitor and waited for
// while niri still lists it where it was, however many of niri's events
// come, the second judged only once niri has moved the first, and beside
// it. Then the wait's edges: a last try waited for only while one after it
// is still to be judged; 8 s a move, a stale move not waited on, 30 s of
// waits run out in all, waits kept as settling is asked again and begun
// afresh in a settling begun again, a wait cut short by a hand-over or the
// lock not charged; a workspace gone or a clock set back ending a wait; one
// niri moves elsewhere, by workspace, column or tile, judged again at once;
// and a move that asks niri nothing not waited for. Whose window the focus
// goes back to while one is waited for is settled in
// sessions-reopen-gives-back.qml beside it. It exits 0 once that holds,
// and otherwise 1, saying what didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "screens-cases.js" as ScreensCases

ShellRoot {
    id: root

    property string stage: "docked"
    // The walk's helpers (ScreensCases.walkCases), bound once the screens
    // are known: naming Sessions sooner would make it before docked asks it.
    property var cases: null

    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })

    function workspacesAre(listed) {
        ScreensCases.workspacesAre(Niri, listed);
    }

    // Both screens there first, as the shell learns them, so a place kept
    // on the monitor is a place on a screen that's there.
    function check() {
        try {
            if (stage === "docked") {
                ScreensCases.docked(Sessions, Niri);
                stage = "looked";
            } else if (stage === "looked") {
                looked();
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    function looked() {
        if (!ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor }))
            return;
        Expect.expect("the shell knows both screens", Sessions.screens["Virtual-2"] === "Gull Wide 2",
            JSON.stringify(Sessions.screens));
        root.cases = ScreensCases.walkCases(Niri, Sessions);
        root.settles();
        Qt.exit(0);
    }

    // Two sessions kept side by side on the monitor's first workspace,
    // reopened on the laptop's screen while the monitor was gone, and
    // settled now that it's back, each round called as reopenSettling would.
    function settles() {
        const cases = root.cases;
        cases.laptopHolds([7, 8]);
        const first = cases.keptAt(7, 1);
        const second = cases.keptAt(8, 2);
        cases.reopened([first, second]);
        const before = cases.movesOf(7);
        const asked = cases.askedOf(8);
        const said = () => `${cases.movesOf(7) - before} moves of 7, ${first.tries} tries, `
            + `${cases.askedOf(8) - asked} asks of 8`;
        cases.rounds(1);
        Expect.expect("the first session is moved to the monitor once",
            cases.movesOf(7) === before + 1 && first.tries === 1 && first.moved !== undefined,
            said());
        // niri hasn't carried it out: rounds within the wait move nothing,
        // however many niri's events bring, nor judge the one after it, and
        // the wait brings its own next round within a second. The clock is
        // moved 4 s of the 8, since the real one runs beneath it: a builder
        // stalled 4 s in these rounds would run the wait out, and a span
        // of 4 s or under fails here.
        cases.rounds(20);
        Sessions.clockShift += 4000;
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("for 4 s, while niri lists it where it was, nothing more is moved",
            cases.movesOf(7) === before + 1 && cases.askedOf(8) === asked
                && Sessions.reopening?.settling === true, said());
        Expect.expect("a wait brings its own next round within a second",
            Sessions.settleTimer.running && Sessions.settleTimer.interval <= 1000,
            `${Sessions.settleTimer.running} ${Sessions.settleTimer.interval}`);
        // niri carries it out: it holds, and the second goes beside it on
        // the monitor, not beside where it was on the laptop's screen.
        cases.monitorHolds7();
        cases.rounds(1);
        const joined = Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === 8
            && act.MoveWindowToWorkspace.reference?.Id === 14).length;
        Expect.expect("once niri has moved the first, it holds and the second is sent beside it",
            first.landed === true && joined === 1 && cases.movesOf(7) === before + 1,
            `${joined} joined, ${said()}`);
        Expect.expect("a wait niri ends by moving its window spends none of the 30 s",
            (Sessions.reopening.ranOutMs ?? 0) === 0, JSON.stringify(Sessions.reopening));
        cases.listsAt(8, 14, [2, 1]);
        cases.rounds(1);
        Expect.expect("once niri has moved the second, it holds and settling ends",
            second.landed === true && Sessions.reopening?.settling !== true,
            `${JSON.stringify(second)} ${JSON.stringify(Sessions.reopening)}`);
        root.lastTry();
        root.quietly();
        root.landsElsewhere();
        root.movesAlone();
        root.staleMove();
        root.waitsAgain();
        root.cutShort();
        root.lockCut();
        root.withinAll();
        root.asksNothing();
        console.log("a session niri is slow to move is waited for, and its kin judged after it");
    }

    // A window's last try is waited for while one after it is still to be
    // judged, and not once none is.
    function lastTry() {
        const cases = root.cases;
        cases.laptopHolds([7, 8]);
        const first = Object.assign(cases.keptAt(7, 1), { tries: 2 });
        const second = cases.keptAt(8, 2);
        cases.reopened([first, second]);
        const before = cases.movesOf(7);
        const asked = cases.askedOf(8);
        const said = () => `${cases.movesOf(7) - before} moves of 7, `
            + `${cases.askedOf(8) - asked} asks of 8, ${JSON.stringify(Sessions.reopening)}`;
        cases.rounds(4);
        Expect.expect("a last try is waited for while one after it is still to be judged",
            first.tries === 3 && cases.movesOf(7) === before + 1 && cases.askedOf(8) === asked
                && Sessions.reopening?.settling === true, said());
        second.landed = true;
        cases.rounds(1);
        Expect.expect("and not once none is: settling ends",
            cases.movesOf(7) === before + 1 && Sessions.reopening?.settling !== true, said());
    }

    // A wait the lock cut short isn't charged as run out once the lock
    // lets go: niri moves nothing behind it, so the window is moved again
    // and waited for afresh.
    function lockCut() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const cut = cases.keptAt(7, 1);
        cases.reopened([cut]);
        cases.rounds(2);
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        Sessions.clockShift += 9000;
        cases.rounds(1);
        Sessions.behindTheLock = false;
        Sessions.lockGone();
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("a wait the lock cut short isn't charged as run out",
            cut.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0 && cut.tries === 2,
            `${JSON.stringify(cut)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // One handed over quietly, which takes no focus, waited for after a
    // move that took it, with the focus on its window: none is given back
    // for it. The workspace it was sent to goes while it's waited for, so
    // it's judged again at once; then the clock is set back an hour, which
    // runs the wait out rather than holding it an hour.
    function quietly() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const quiet = Object.assign(cases.keptAt(7, 1), { quiet: true });
        cases.reopened([quiet]);
        Sessions.reopening.back = 90;
        Sessions.reopening.focused = true;
        Niri.current = 7;
        const before = cases.movesOf(7);
        const backsBefore = cases.backs(90);
        const said = () => `${cases.movesOf(7) - before} moves, `
            + `${cases.backs(90) - backsBefore} backs, ${JSON.stringify(Sessions.reopening)}`;
        cases.rounds(3);
        Expect.expect("a quiet move is waited for, with no focus given back",
            cases.movesOf(7) === before + 1 && cases.backs(90) === backsBefore, said());
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2", active_window_id: 91 },
            { id: 18, idx: 2, output: "Virtual-2" }
        ]);
        cases.rounds(1);
        const to = Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === 7).pop();
        Expect.expect("once the workspace it was sent to is gone, it's sent where it goes now",
            cases.movesOf(7) === before + 2 && to.MoveWindowToWorkspace.reference?.Id === 18,
            said());
        cases.rounds(2);
        Sessions.clockShift -= 3600000;
        cases.rounds(1);
        Expect.expect("a clock set back runs the wait out", cases.movesOf(7) === before + 3,
            said());
        cases.rounds(1);
        Expect.expect("and settling ends", Sessions.reopening?.settling !== true, said());
    }

    // One niri moves, but not where it was sent, is moved again a round on
    // rather than waited for: first to another tile of its column, then to
    // another column.
    function landsElsewhere() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const off = cases.keptAt(7, 1);
        cases.reopened([off]);
        const before = cases.movesOf(7);
        cases.rounds(2);
        cases.listsAt(7, 6, [2, 2]);
        cases.rounds(1);
        Expect.expect("one niri moves to another tile is moved again a round on",
            cases.movesOf(7) === before + 2 && off.tries === 2, JSON.stringify(off));
        cases.rounds(1);
        cases.listsAt(7, 6, [1, 2]);
        cases.rounds(1);
        Expect.expect("and one niri moves to another column",
            cases.movesOf(7) === before + 3 && off.tries === 3, JSON.stringify(off));
    }

    // One alone on a laptop workspace, sent to the monitor's empty one,
    // lands in the same column and tile there: the workspace alone says
    // niri moved it, so it's judged at once, held, not waited for.
    function movesAlone() {
        const cases = root.cases;
        Niri.windows = {
            "90": { id: 90, pid: 900, workspace_id: 6, opened: "kitty",
                layout: { pos_in_scrolling_layout: [1, 1] } },
            "7": { id: 7, pid: 70, workspace_id: 8, opened: "pi-session.7",
                layout: { pos_in_scrolling_layout: [1, 1] } }
        };
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 8, idx: 2, output: "Virtual-1", active_window_id: 7 },
            { id: 10, idx: 1, output: "Virtual-2", active_window_id: 91 },
            { id: 14, idx: 2, output: "Virtual-2" }
        ]);
        const alone = cases.keptAt(7, 1);
        cases.reopened([alone]);
        const before = cases.movesOf(7);
        cases.rounds(1);
        cases.monitorHolds7();
        cases.rounds(1);
        Expect.expect("one niri moved to the same place on another workspace is held at once",
            alone.landed === true && cases.movesOf(7) === before + 1
                && Sessions.reopening?.settling !== true, JSON.stringify(alone));
    }

    // A move older than its span by settling's first look, as one asked as
    // its window opened, isn't waited on and costs nothing: the window is
    // moved again, and that move is waited for.
    function staleMove() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const old = cases.keptAt(7, 1);
        cases.reopened([old]);
        cases.rounds(1);
        Sessions.clockShift += 9000;
        cases.rounds(1);
        Expect.expect("a move never waited on, past its span, is moved again at no cost",
            old.tries === 2 && old.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0,
            `${JSON.stringify(old)} ${JSON.stringify(Sessions.reopening)}`);
        cases.rounds(1);
        Expect.expect("and that move is waited for",
            old.tries === 2 && old.moved?.waiting === true, JSON.stringify(old));
    }

    // A window whose wait ran out, with tries left, isn't waited for again
    // as settling is asked again while it runs, as placeBehind asks it;
    // it is in a settling begun again, as when its screen is back.
    function waitsAgain() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const again = cases.keptAt(7, 1);
        cases.reopened([again]);
        cases.rounds(2);
        Sessions.clockShift += 9000;
        cases.rounds(1);
        Expect.expect("its wait runs out and it's moved again",
            again.ranOut === true && again.tries === 2, JSON.stringify(again));
        Sessions.settleReopened();
        Expect.expect("settling asked again while it runs keeps its waits",
            again.ranOut === true && Sessions.reopening.ranOutMs > 0,
            JSON.stringify(Sessions.reopening));
        // A walk handed sessions meanwhile ends settling, as reopenAll does.
        Sessions.reopening.settling = false;
        Sessions.settleReopened();
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("a settling begun again waits for it again",
            again.ranOut !== true && again.tries === 2 && Sessions.reopening?.settling === true
                && Sessions.settleTimer.running, JSON.stringify(again));
    }

    // A wait cut short as sessions are handed over, which join the walk
    // and settle it again past the wait's span, isn't charged as run out:
    // the window is moved again, at no cost. The hand-over is a real one,
    // so a join that leaves settling standing fails here.
    function cutShort() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const cut = cases.keptAt(7, 1);
        cases.reopened([cut]);
        cases.rounds(2);
        Sessions.clockShift += 9000;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("a wait cut short by a hand-over isn't charged as run out",
            cut.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0 && cut.tries === 2,
            `${JSON.stringify(cut)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // Once a settling's waits that ran out come to 30 s, a window it moves
    // next isn't waited for; a settling begun again waits again.
    function withinAll() {
        const cases = root.cases;
        cases.laptopHolds([8, 7]);
        const first = cases.keptAt(7, 1);
        const second = cases.keptAt(8, 2);
        cases.reopened([first, second]);
        // As though three windows' waits had run out before these.
        Sessions.reopening.ranOutMs = 24000;
        const said = () => `${JSON.stringify(first)} ${JSON.stringify(second)}`;
        cases.rounds(2);
        Sessions.clockShift += 9000;
        cases.rounds(3);
        Expect.expect("the first is moved three times, and the second once",
            first.tries === 3 && second.tries === 1 && second.moved !== undefined, said());
        cases.rounds(1);
        Expect.expect("with 30 s of waits run out, the second is moved again the next round",
            second.tries === 2, said());
        Sessions.reopening.settling = false;
        Sessions.settleReopened();
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("a settling begun again waits again",
            second.tries === 2 && Sessions.reopening?.settling === true
                && Sessions.settleTimer.running, said());
    }

    // One already in the column of the one it goes after, stacked under
    // it, which moveTo asks niri nothing to move: it isn't waited for, and
    // its three tries come a round apart, as before. It's left stacked, a
    // miss older than the wait: a fix to moveTo that takes it into a
    // column of its own is meant to change what this expects.
    function asksNothing() {
        const cases = root.cases;
        Niri.windows = {
            "90": { id: 90, pid: 900, workspace_id: 6, opened: "kitty",
                layout: { pos_in_scrolling_layout: [1, 1] } },
            "7": { id: 7, pid: 70, workspace_id: 14, opened: "pi-session.7",
                layout: { pos_in_scrolling_layout: [1, 1] } },
            "8": { id: 8, pid: 80, workspace_id: 14, opened: "pi-session.8",
                layout: { pos_in_scrolling_layout: [1, 2] } }
        };
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 14, idx: 1, output: "Virtual-2", active_window_id: 7 },
            { id: 10, idx: 2, output: "Virtual-2", active_window_id: 91 }
        ]);
        const under = cases.keptAt(8, 2);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), under]);
        const asked = cases.askedOf(8);
        cases.rounds(1);
        Expect.expect("a move that asks niri nothing is not waited for",
            under.tries === 1 && under.moved === undefined && cases.askedOf(8) === asked,
            JSON.stringify(under));
        cases.rounds(3);
        Expect.expect("its three tries come a round apart and settling ends",
            under.tries === 3 && Sessions.reopening?.settling !== true,
            `${JSON.stringify(under)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // The screens are learned on a timer of Sessions' own, so each step is
    // looked at often rather than heard.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    Timer {
        running: true
        interval: 20000
        onTriggered: Expect.fail(`still at ${root.stage}: ${JSON.stringify(Niri.acts)} `
            + `${JSON.stringify(Sessions.screens)}`)
    }
}
