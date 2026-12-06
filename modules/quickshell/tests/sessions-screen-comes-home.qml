pragma ComponentBehavior: Bound
// Unplugs the monitor and plugs it back in under Sessions
// (modules/quickshell/Sessions.qml), with niri stood in
// (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml): the laptop's screen with Joel's
// window on its one workspace, and the monitor's two. niri sends the monitor's two workspaces to
// the laptop's screen, and the shell hears the screens as niri said them
// before, the monitor still among them, and sends nothing to it until
// niri catches up and names the laptop's screen alone. Once the
// monitor is back, niri gives back only the
// first, since a window opened in the second meanwhile. niri never answers
// the shell's look at the screens as the monitor comes, as when it lagged
// and dropped its connection at a redock on 2026-11-15, and the second
// workspace still goes back to the monitor once niri answers a look again.
// Then a second monitor alike the first, as two of one model without serials
// are, comes and goes: its workspace waits while only the first is there, and
// goes to it once it's back, on a connector of its own, and isn't noted away
// again as niri moves it. Last, two sessions reopened while the monitor was
// gone: the first is moved back to it and waited for while niri still lists
// it where it was, however many of niri's events come, the second judged only
// once niri has moved the first, and beside it. One niri never moves has
// Joel's window focused while it's waited for, and after 8 s its later tries
// come a round apart; one whose move asks niri nothing isn't waited for. It
// exits 0 once that holds, and otherwise 1, saying what didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    property string stage: "docked"
    property real heldSince: 0
    property real twinGoneSince: 0
    property real settledSince: 0

    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })
    readonly property var twin: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })

    function workspacesAre(listed) {
        const now = {};
        for (const one of listed)
            now[one.id] = Object.assign({ is_focused: false, active_window_id: null }, one);
        Niri.workspaces = now;
        Niri.revision += 1;
    }

    // Answers the oldest look at the screens waiting, with these outputs,
    // and says whether one was waiting.
    function answerOutputs(outputs) {
        const waiting = Niri.asked.find(one => one.asking === "Outputs");
        if (waiting === undefined)
            return false;
        Niri.asked = Niri.asked.filter(one => one !== waiting);
        waiting.answer({ Outputs: outputs });
        return true;
    }

    function movedHome(id) {
        return Niri.acts.filter(act => act.MoveWorkspaceToMonitor?.reference?.Id === id)
            .map(act => act.MoveWorkspaceToMonitor.output);
    }

    function check() {
        try {
            if (stage === "docked")
                docked();
            else if (stage === "looked")
                looked();
            else if (stage === "undocked")
                undocked();
            else if (stage === "heardLate")
                heardLate();
            else if (stage === "redocked")
                redocked();
            else if (stage === "answered")
                answered();
            else if (stage === "twinned")
                twinned();
            else if (stage === "twinGone")
                twinGone();
            else if (stage === "twinBack")
                twinBack();
            else if (stage === "twinHome")
                twinHome();
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // Both screens there, as the shell first learns them. Sessions is made
    // as it's first named, so it's asked first, to see the workspaces as
    // they are before any moves.
    function docked() {
        Sessions.lookAtScreens(() => {});
        Niri.windows = { "90": { id: 90, pid: 900, workspace_id: 6, opened: "kitty",
            layout: { pos_in_scrolling_layout: [1, 1] } } };
        Niri.current = 90;
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 14, idx: 2, output: "Virtual-2" }
        ]);
        stage = "looked";
    }

    function looked() {
        if (!root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor }))
            return;
        Expect.expect("the shell knows both screens", Sessions.screens["Virtual-2"] === "Gull Wide 2",
            JSON.stringify(Sessions.screens));
        // The monitor goes, and niri puts its workspaces after the laptop's.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 2, output: "Virtual-1" },
            { id: 14, idx: 3, output: "Virtual-1" }
        ]);
        stage = "undocked";
    }

    // The shell notes both away from the monitor, then looks at the screens
    // as they settle, and hears them as niri said them before the monitor
    // went, as a niri slow under load does (vm-screens-keep-places, 21 and
    // 22 Nov): the monitor isn't there to go back to, since niri lists no
    // workspace on it.
    function undocked() {
        const away = (Sessions.awayFrom["Gull Wide 2"] ?? []).map(one => one.id);
        if (away.length < 2 || !root.answerOutputs({ "Virtual-1": root.laptop,
            "Virtual-2": root.monitor }))
            return;
        Expect.expect("both the monitor's workspaces are noted away from it",
            away.includes(10) && away.includes(14), JSON.stringify(Sessions.awayFrom));
        root.heldSince = Date.now();
        stage = "heardLate";
    }

    function heardLate() {
        if (Date.now() - root.heldSince < 3000)
            return;
        Expect.expect("nothing went to the monitor niri said before it went",
            movedHome(10).length === 0 && movedHome(14).length === 0, JSON.stringify(Niri.acts));
        const away = (Sessions.awayFrom["Gull Wide 2"] ?? []).map(one => one.id);
        Expect.expect("both still wait for the monitor", away.includes(10) && away.includes(14),
            JSON.stringify(Sessions.awayFrom));
        // niri catches up, and a later look hears the laptop's screen alone,
        // so what the shell last heard before the redock is true again.
        Sessions.lookAtScreens(() => {});
        if (!root.answerOutputs({ "Virtual-1": root.laptop }))
            Expect.fail("the shell didn't look at the screens again");
        root.heldSince = 0;
        // The monitor comes back. niri gives it its first workspace and an
        // empty one, and keeps the second, a window having opened in it.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 14, idx: 2, output: "Virtual-1", active_window_id: 91 },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 20, idx: 2, output: "Virtual-2" }
        ]);
        stage = "redocked";
    }

    // The shell looks at the screens again, and niri never answers, as on a
    // connection that closed.
    function redocked() {
        const waiting = Niri.asked.find(one => one.asking === "Outputs");
        if (waiting === undefined)
            return;
        if (root.heldSince === 0)
            root.heldSince = Date.now();
        if (Date.now() - root.heldSince < 3000)
            return;
        Expect.expect("nothing went home while niri hadn't answered", movedHome(14).length === 0,
            JSON.stringify(Niri.acts));
        Niri.asked = Niri.asked.filter(one => one !== waiting);
        stage = "answered";
    }

    // Any look after that is answered at once, and the workspace niri kept
    // on the laptop's screen goes to the monitor, the one it gave back left.
    function answered() {
        root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor });
        if (movedHome(14).length === 0)
            return;
        Expect.expect("the workspace niri kept goes to the monitor",
            movedHome(14).every(output => output === "Virtual-2"), JSON.stringify(Niri.acts));
        Expect.expect("the one niri gave back is left there", movedHome(10).length === 0,
            JSON.stringify(Niri.acts));
        console.log("a screen niri is late to name still takes its workspaces back");
        // niri moves it, and a second monitor alike the first comes on
        // Virtual-3 with a workspace of its own.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 14, idx: 2, output: "Virtual-2", active_window_id: 91 },
            { id: 30, idx: 1, output: "Virtual-3" }
        ]);
        Sessions.lookAtScreens(() => {});
        stage = "twinned";
    }

    function twinned() {
        root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor,
            "Virtual-3": root.twin });
        if (Sessions.screens["Virtual-3"] !== "Gull Wide 2")
            return;
        // The second monitor goes, and niri puts its workspace on the
        // laptop's screen. A connector comes in the same moment, which
        // could be the one going on another, so it's no other screen.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 30, idx: 2, output: "Virtual-1" },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 14, idx: 2, output: "Virtual-2", active_window_id: 91 },
            { id: 40, idx: 1, output: "Virtual-5" }
        ]);
        stage = "twinGone";
    }

    // The first monitor, alike it, is still there, so it isn't the second
    // come back: the workspace waits on the laptop's screen. The five
    // seconds count from the shell saying it holds it back, so they're
    // seconds comeHome had to move it, however slow the start.
    function twinGone() {
        root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor });
        const away = (Sessions.awayFrom["Gull Wide 2"] ?? []).find(one => one.id === 30);
        if (away === undefined || !Sessions.heldSaid.includes(30))
            return;
        if (root.twinGoneSince === 0) {
            Expect.expect("the second monitor's workspace is noted with the other screens as it left",
                JSON.stringify(away.others) === JSON.stringify({ "Virtual-1": "Lark Book 1",
                    "Virtual-2": "Gull Wide 2" }), JSON.stringify(Sessions.awayFrom));
            root.twinGoneSince = Date.now();
        }
        if (Date.now() - root.twinGoneSince < 5000)
            return;
        Expect.expect("nothing went to the monitor alike the one gone", movedHome(30).length === 0,
            JSON.stringify(Niri.acts));
        // It comes back on a connector of its own, with a workspace niri
        // makes there.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 30, idx: 2, output: "Virtual-1" },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 14, idx: 2, output: "Virtual-2", active_window_id: 91 },
            { id: 31, idx: 1, output: "Virtual-4" }
        ]);
        stage = "twinBack";
    }

    function twinBack() {
        root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor,
            "Virtual-4": root.twin });
        if (movedHome(30).length === 0)
            return;
        Expect.expect("the second monitor's workspace goes to it on its new connector",
            movedHome(30).every(output => output === "Virtual-4"), JSON.stringify(Niri.acts));
        // niri moves it there.
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2" },
            { id: 14, idx: 2, output: "Virtual-2", active_window_id: 91 },
            { id: 30, idx: 1, output: "Virtual-4" },
            { id: 31, idx: 2, output: "Virtual-4" }
        ]);
        root.settledSince = Date.now();
        stage = "twinHome";
    }

    // Gone from the laptop's screen to the one it was sent to, it isn't
    // noted away from the connector it left before.
    function twinHome() {
        root.answerOutputs({ "Virtual-1": root.laptop, "Virtual-2": root.monitor,
            "Virtual-4": root.twin });
        if (Date.now() - root.settledSince < 3000)
            return;
        Expect.expect("no workspace waits once each is home", Object.keys(Sessions.awayFrom).length === 0,
            JSON.stringify(Sessions.awayFrom));
        console.log("a monitor alike another takes its workspace back, on whatever connector");
        root.settles();
        Qt.exit(0);
    }

    // What was asked of niri for window `id`: to go to a workspace, or
    // that and the focus.
    function movesOf(id) {
        return Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === id).length;
    }
    function askedOf(id) {
        return Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === id
            || act.FocusWindow?.id === id).length;
    }
    // Joel's window and these sessions' on the laptop's screen, in this
    // order after his, while the monitor is back with its two workspaces.
    function laptopHolds(ids) {
        const windows = { "90": { id: 90, pid: 900, workspace_id: 6, opened: "kitty",
            layout: { pos_in_scrolling_layout: [1, 1] } } };
        ids.forEach((id, at) => windows[id] = { id, pid: id * 10, workspace_id: 6,
            opened: `pi-session.${id}`, layout: { pos_in_scrolling_layout: [at + 2, 1] } });
        Niri.windows = windows;
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2", active_window_id: 91 },
            { id: 14, idx: 2, output: "Virtual-2" }
        ]);
    }
    function keptAt(id, column) {
        return { id, away: null, quiet: false, at: { output: "Virtual-2", screen: "Gull Wide 2",
            workspace: 1, column, tile: 1 } };
    }
    function reopened(placed) {
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        Sessions.reopening = { waiting: null, late: [], queue: [], placed, behind: [],
            begun: [], looking: null, settling: true, rounds: 0, back: null, focused: false };
    }
    // Rounds as niri's events bring them, 150 ms apart, with no time
    // passing between them as the case sees it, so they spend none of a
    // wait; time passes as a move's stamp is set back.
    function rounds(count) {
        for (let round = 0; round < count; round += 1)
            Sessions.settleNextReopened();
    }

    // Two sessions kept side by side on the monitor's first workspace,
    // reopened on the laptop's screen while the monitor was gone, and
    // settled now that it's back, each round called as reopenSettling would.
    function settles() {
        root.laptopHolds([7, 8]);
        const first = root.keptAt(7, 1);
        const second = root.keptAt(8, 2);
        root.reopened([first, second]);
        const before = root.movesOf(7);
        const asked = root.askedOf(8);
        const said = () => `${root.movesOf(7) - before} moves of 7, ${first.tries} tries, `
            + `${root.askedOf(8) - asked} asks of 8`;
        root.rounds(1);
        Expect.expect("the first session is moved to the monitor once",
            root.movesOf(7) === before + 1 && first.tries === 1 && first.moved !== undefined,
            said());
        // niri hasn't carried it out: rounds within the wait move nothing,
        // however many niri's events bring, nor judge the one after it, and
        // the wait brings its own next round within a second.
        root.rounds(20);
        first.moved.at -= 5000;
        Sessions.settleTimer.stop();
        root.rounds(1);
        Expect.expect("for 5 s, while niri still lists it where it was, nothing more is moved",
            root.movesOf(7) === before + 1 && root.askedOf(8) === asked
                && Sessions.reopening?.settling === true, said());
        Expect.expect("a wait brings its own next round within a second",
            Sessions.settleTimer.running && Sessions.settleTimer.interval <= 1000,
            `${Sessions.settleTimer.running} ${Sessions.settleTimer.interval}`);
        // niri carries it out: it holds, and the second goes beside it on
        // the monitor, not beside where it was on the laptop's screen.
        Niri.windows = Object.assign({}, Niri.windows, { "7": Object.assign({}, Niri.windows["7"],
            { workspace_id: 14, layout: { pos_in_scrolling_layout: [1, 1] } }) });
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 14, idx: 1, output: "Virtual-2", active_window_id: 7 },
            { id: 10, idx: 2, output: "Virtual-2", active_window_id: 91 }
        ]);
        root.rounds(1);
        const joined = Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === 8
            && act.MoveWindowToWorkspace.reference?.Id === 14).length;
        Expect.expect("once niri has moved the first, it holds and the second is sent beside it",
            first.landed === true && joined === 1 && root.movesOf(7) === before + 1,
            `${joined} joined, ${said()}`);
        Niri.windows = Object.assign({}, Niri.windows, { "8": Object.assign({}, Niri.windows["8"],
            { workspace_id: 14, layout: { pos_in_scrolling_layout: [2, 1] } }) });
        Niri.revision += 1;
        root.rounds(1);
        Expect.expect("once niri has moved the second, it holds and settling ends",
            second.landed === true && Sessions.reopening?.settling !== true,
            `${JSON.stringify(second)} ${JSON.stringify(Sessions.reopening)}`);
        root.givesUp();
        root.asksNothing();
        console.log("a session niri is slow to move is waited for, and its kin judged after it");
    }

    // One that niri never moves, kept before one that opened where it
    // goes: Joel's window has the focus back while it's waited for, and
    // once 8 s are past its later tries come a round apart and it's given
    // up on at once, since the one after it needs no judging.
    function givesUp() {
        root.laptopHolds([7, 8]);
        const stuck = root.keptAt(7, 1);
        const landed = Object.assign(root.keptAt(8, 2), { landed: true });
        root.reopened([stuck, landed]);
        Sessions.reopening.back = 90;
        const before = root.movesOf(7);
        const backs = () => Niri.acts.filter(act => act.FocusWindow?.id === 90).length;
        const backsBefore = backs();
        const said = () => `${root.movesOf(7) - before} moves, ${backs() - backsBefore} backs, `
            + JSON.stringify(Sessions.reopening);
        root.rounds(5);
        Expect.expect("while it's waited for, Joel's window has the focus back, asked once",
            root.movesOf(7) === before + 1 && backs() === backsBefore + 1, said());
        stuck.moved.at -= 9000;
        root.rounds(1);
        Expect.expect("after 9 s it's moved again", root.movesOf(7) === before + 2, said());
        root.rounds(2);
        Expect.expect("its later tries come a round apart, and settling ends after the last",
            root.movesOf(7) === before + 3 && stuck.tries === 3
                && Sessions.reopening?.settling !== true, said());
    }

    // One already in the column of the one it goes after, stacked under
    // it, which moveTo asks niri nothing to move: it isn't waited for, and
    // its three tries come a round apart, as before.
    function asksNothing() {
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
        const under = root.keptAt(8, 2);
        root.reopened([Object.assign(root.keptAt(7, 1), { landed: true }), under]);
        const asked = root.askedOf(8);
        root.rounds(1);
        Expect.expect("a move that asks niri nothing is not waited for",
            under.tries === 1 && under.moved === undefined && root.askedOf(8) === asked,
            JSON.stringify(under));
        root.rounds(3);
        Expect.expect("its three tries come a round apart and settling ends",
            under.tries === 3 && Sessions.reopening?.settling !== true,
            `${JSON.stringify(under)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // Every step waits on a timer of Sessions' own, so each is looked at
    // often rather than heard.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    Timer {
        running: true
        interval: 50000
        onTriggered: Expect.fail(`still at ${root.stage}: ${JSON.stringify(Niri.acts)} `
            + `${JSON.stringify(Sessions.awayFrom)} ${JSON.stringify(Sessions.screens)}`)
    }
}
