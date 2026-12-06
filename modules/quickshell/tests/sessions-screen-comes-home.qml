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
// once niri has moved the first, and beside it. Then the wait's edges: a last
// try waited for only while one after it is still to be judged; the focus
// given back to the window Joel began in while one is waited for, only from
// a window the walk focused last, by a move, a join's neighbour or opening
// it there, never one Joel asked for, and from each once, a walk joined
// after it's done beginning where he is; 8 s a move, a stale move not
// waited on, 30 s of waits run out in all, waits kept as settling is asked
// again and begun afresh in a settling begun again, a wait cut short by a
// hand-over or the lock not charged; a workspace gone or a clock set back ending a wait; one niri
// moves elsewhere, by workspace, column or tile, judged again at once; and a
// move that asks niri nothing not waited for. It exits 0 once that holds,
// and otherwise 1, saying what didn't.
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
            begun: [], looking: null, settling: true, rounds: 0, back: null, began: 90,
            focused: false };
        // Each case begins with Joel in his window, whatever the last left.
        Niri.current = 90;
    }
    // niri lists window `id` on workspace `workspace` at `place`.
    function listsAt(id, workspace, place) {
        Niri.windows = Object.assign({}, Niri.windows, { [id]: Object.assign({},
            Niri.windows[id], { workspace_id: workspace,
                layout: { pos_in_scrolling_layout: place } }) });
        Niri.revision += 1;
    }
    // The monitor's first workspace holding window 7, as once niri has
    // carried out its move there.
    function monitorHolds7() {
        root.listsAt(7, 14, [1, 1]);
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 14, idx: 1, output: "Virtual-2", active_window_id: 7 },
            { id: 10, idx: 2, output: "Virtual-2", active_window_id: 91 }
        ]);
    }
    // Rounds as niri's events bring them, 150 ms apart, with no time
    // passing between them as the case sees it, so they spend none of a
    // wait; time passes as the case moves Sessions' clock.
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
        // the wait brings its own next round within a second. The clock is
        // moved 4 s of the 8, since the real one runs beneath it: a builder
        // stalled 4 s in these rounds would run the wait out, and a span
        // of 4 s or under fails here.
        root.rounds(20);
        Sessions.clockShift += 4000;
        Sessions.settleTimer.stop();
        root.rounds(1);
        Expect.expect("for 4 s, while niri lists it where it was, nothing more is moved",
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
        Expect.expect("a wait niri ends by moving its window spends none of the 30 s",
            (Sessions.reopening.ranOutMs ?? 0) === 0, JSON.stringify(Sessions.reopening));
        Niri.windows = Object.assign({}, Niri.windows, { "8": Object.assign({}, Niri.windows["8"],
            { workspace_id: 14, layout: { pos_in_scrolling_layout: [2, 1] } }) });
        Niri.revision += 1;
        root.rounds(1);
        Expect.expect("once niri has moved the second, it holds and settling ends",
            second.landed === true && Sessions.reopening?.settling !== true,
            `${JSON.stringify(second)} ${JSON.stringify(Sessions.reopening)}`);
        root.lastTry();
        root.givesUp();
        root.keepsHisWindow();
        root.openedFocused();
        root.beganNowhere();
        root.beginsWhereHeIs();
        root.earlierIsHis();
        root.earlierFocus();
        root.fromNeighbour();
        root.columnMove();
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
    function backs(id) {
        return Niri.acts.filter(act => act.FocusWindow?.id === id).length;
    }

    // A window's last try is waited for while one after it is still to be
    // judged, and not once none is.
    function lastTry() {
        root.laptopHolds([7, 8]);
        const first = Object.assign(root.keptAt(7, 1), { tries: 2 });
        const second = root.keptAt(8, 2);
        root.reopened([first, second]);
        const before = root.movesOf(7);
        const asked = root.askedOf(8);
        const said = () => `${root.movesOf(7) - before} moves of 7, `
            + `${root.askedOf(8) - asked} asks of 8, ${JSON.stringify(Sessions.reopening)}`;
        root.rounds(4);
        Expect.expect("a last try is waited for while one after it is still to be judged",
            first.tries === 3 && root.movesOf(7) === before + 1 && root.askedOf(8) === asked
                && Sessions.reopening?.settling === true, said());
        second.landed = true;
        root.rounds(1);
        Expect.expect("and not once none is: settling ends",
            root.movesOf(7) === before + 1 && Sessions.reopening?.settling !== true, said());
    }

    // One that niri never moves, kept before one that opened where it
    // goes. While it's waited for, a window Joel goes to that no move
    // focused stays his, a session's among them; with the focus on the
    // window the move focused, his own is given it back, once; and his is
    // focused again after the later tries, a round apart once 8 s are past.
    function givesUp() {
        root.laptopHolds([7, 8, 95]);
        const stuck = root.keptAt(7, 1);
        const landed = Object.assign(root.keptAt(8, 2), { landed: true });
        root.reopened([stuck, landed]);
        Sessions.reopening.back = 90;
        const before = root.movesOf(7);
        const old = root.backs(90);
        const said = () => `${root.movesOf(7) - before} moves, ${root.backs(90) - old} backs, `
            + JSON.stringify(Sessions.reopening);
        root.rounds(1);
        Niri.current = 95;
        root.rounds(2);
        Expect.expect("a window of his own Joel went to meanwhile keeps the focus",
            root.movesOf(7) === before + 1 && root.backs(90) === old, said());
        Niri.current = 8;
        root.rounds(2);
        Expect.expect("and so does a session's no move focused",
            root.movesOf(7) === before + 1 && root.backs(90) === old, said());
        // niri carries out the move's focus, and not the move.
        Niri.current = 7;
        root.rounds(3);
        Expect.expect("once the move has the focus, his window has it back, asked once",
            root.movesOf(7) === before + 1 && root.backs(90) === old + 1, said());
        Sessions.clockShift += 9000;
        root.rounds(1);
        Expect.expect("after 9 s it's moved again", root.movesOf(7) === before + 2, said());
        root.rounds(2);
        const last = Niri.acts[Niri.acts.length - 1];
        Expect.expect("its later tries come a round apart, and settling ends after the last",
            root.movesOf(7) === before + 3 && stuck.tries === 3
                && Sessions.reopening?.settling !== true, said());
        Expect.expect("his window is focused after the last move",
            last.FocusWindow?.id === 90 && root.backs(90) === old + 2, JSON.stringify(last));
    }

    // A session's window none of the walk's moves focused has the focus
    // through settling, a wait among it: it isn't taken for his, nothing
    // is focused while it's waited for, and the window Joel was in when
    // the walk began is the one focused at the end.
    function keepsHisWindow() {
        root.laptopHolds([7, 50]);
        root.reopened([root.keptAt(7, 1)]);
        Sessions.reopening.back = 90;
        Sessions.reopening.focused = true;
        Niri.current = 50;
        const acts = Niri.acts.length;
        root.rounds(1);
        const asked = Niri.acts.length;
        root.rounds(2);
        Expect.expect("while a move is waited for, nothing is focused from it",
            Niri.acts.length === asked && asked > acts, JSON.stringify(Niri.acts.slice(acts)));
        root.monitorHolds7();
        root.rounds(1);
        const last = Niri.acts[Niri.acts.length - 1];
        Expect.expect("and his window is focused at the end, not taken to be that one",
            Sessions.reopening?.settling !== true && last.FocusWindow?.id === 90,
            `${JSON.stringify(last)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // Session 50 as niri opens it, waited for by the walk with `how`.
    function opens50(how) {
        Sessions.reopening.waiting = Object.assign({ classed: null, at: null, opened: 50,
            said: false, focuses: false, asked: false, away: null, kept: null, quiet: false,
            quest: "", from: "", id: "s-50", orchestratedBy: "" }, how);
        Sessions.placeOpened();
        Sessions.settleTimer.stop();
        return (Sessions.reopening.focusedBy ?? []).includes(50);
    }

    // One the walk opened where its place was focused has the keys the
    // walk gave it, and placeOpened notes it; one that opened beside Joel,
    // or that he asked for by itself, isn't. Those keys are given back
    // while a move is waited for, and only once, so going back into it
    // while a later one is waited for leaves him there.
    function openedFocused() {
        root.laptopHolds([7, 8, 50]);
        root.reopened([]);
        Expect.expect("one opened beside Joel isn't noted as the walk's focus",
            !root.opens50({}), JSON.stringify(Sessions.reopening));
        root.reopened([]);
        Expect.expect("nor one he asked for by itself",
            !root.opens50({ focuses: true, asked: true }), JSON.stringify(Sessions.reopening));
        const first = Object.assign(root.keptAt(7, 1), { quiet: true });
        const later = Object.assign(root.keptAt(8, 2), { quiet: true });
        root.reopened([first, later]);
        Expect.expect("one opened where its place was focused is",
            root.opens50({ focuses: true }), JSON.stringify(Sessions.reopening));
        Sessions.reopening.back = 90;
        Niri.current = 50;
        const old = root.backs(90);
        root.rounds(3);
        Expect.expect("the keys one opened with are given back while a move is waited for",
            root.backs(90) === old + 1, JSON.stringify(Sessions.reopening));
        root.monitorHolds7();
        Niri.current = 50;
        root.rounds(3);
        Expect.expect("once: gone back into it while the next is waited for, he stays",
            later.moved !== undefined && root.backs(90) === old + 1,
            `${JSON.stringify(later)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // A walk begun with no window of Joel's focused, or done and kept for
    // a late window that settles it again elsewhere, takes the window
    // focused at settling to focus at the end; a wait gives the focus
    // back to none.
    function beganNowhere() {
        for (const began of [null, 90]) {
            root.laptopHolds([7, 8]);
            root.reopened([root.keptAt(7, 1)]);
            Sessions.reopening.began = began;
            Sessions.reopening.settling = false;
            Niri.current = 8;
            Sessions.settleReopened();
            Sessions.settleTimer.stop();
            const old = root.backs(8);
            root.rounds(1);
            Niri.current = 7;
            root.rounds(2);
            Expect.expect(`a wait gives nothing back to a window taken at settling (${began})`,
                Sessions.reopening.back === 8 && root.backs(8) === old,
                JSON.stringify(Sessions.reopening));
        }
    }

    // A walk notes the window Joel is in as it begins, and one done but
    // kept for a late window notes it again as sessions join it, so a
    // wait gives back to where he is now.
    function beginsWhereHeIs() {
        root.laptopHolds([7, 95]);
        Sessions.reopening = null;
        Niri.current = 90;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("a walk notes the window Joel began in",
            Sessions.reopening?.began === 90 && Sessions.reopening?.back === 90,
            JSON.stringify(Sessions.reopening));
        root.reopened([]);
        Sessions.reopening.back = null;
        Niri.current = 95;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("and one done notes it again as sessions join it",
            Sessions.reopening?.began === 95 && Sessions.reopening?.back === 95,
            JSON.stringify(Sessions.reopening));
    }

    // Each focus the walk gives takes it from the one before: going into
    // a window the walk focused earlier, or into the last after his own,
    // is Joel's doing, and nothing is given back.
    function earlierIsHis() {
        root.laptopHolds([7, 8, 50, 51]);
        root.reopened([Object.assign(root.keptAt(7, 1), { quiet: true })]);
        Sessions.focusedForWalk([50]);
        Sessions.focusedForWalk([51]);
        Sessions.reopening.back = 90;
        Niri.current = 50;
        const old = root.backs(90);
        root.rounds(3);
        Expect.expect("one the walk focused before its last stays his",
            root.backs(90) === old, JSON.stringify(Sessions.reopening));
        Niri.current = 90;
        Niri.current = 51;
        root.rounds(2);
        Expect.expect("and the last, once he's been back in his own",
            root.backs(90) === old, JSON.stringify(Sessions.reopening));
    }

    // A wait the lock cut short isn't charged as run out once the lock
    // lets go: niri moves nothing behind it, so the window is moved again
    // and waited for afresh.
    function lockCut() {
        root.laptopHolds([7]);
        const cut = root.keptAt(7, 1);
        root.reopened([cut]);
        root.rounds(2);
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        Sessions.clockShift += 9000;
        root.rounds(1);
        Sessions.behindTheLock = false;
        Sessions.lockGone();
        Sessions.settleTimer.stop();
        root.rounds(1);
        Expect.expect("a wait the lock cut short isn't charged as run out",
            cut.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0 && cut.tries === 2,
            `${JSON.stringify(cut)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // The focus a move niri carried out at once took is given back while a
    // later window, moved quietly, is waited for.
    function earlierFocus() {
        root.laptopHolds([7, 8]);
        const first = root.keptAt(7, 1);
        const second = Object.assign(root.keptAt(8, 2), { quiet: true });
        root.reopened([first, second]);
        Sessions.reopening.back = 90;
        const old = root.backs(90);
        const said = () => `${root.backs(90) - old} backs, ${JSON.stringify(first)} `
            + JSON.stringify(second);
        root.rounds(1);
        root.monitorHolds7();
        Niri.current = 7;
        root.rounds(3);
        Expect.expect("while the next is waited for, the focus the first's move took is given back",
            first.landed === true && second.tries === 1 && second.moved !== undefined
                && root.backs(90) === old + 1, said());
    }

    // One sent to join a session already on the monitor focuses that
    // session first: with niri leaving the focus there and the move not
    // carried out, it's given back from the neighbour.
    function fromNeighbour() {
        root.laptopHolds([7, 8]);
        root.monitorHolds7();
        const joining = root.keptAt(8, 2);
        root.reopened([Object.assign(root.keptAt(7, 1), { landed: true }), joining]);
        Sessions.reopening.back = 90;
        const old = root.backs(90);
        root.rounds(1);
        Niri.current = 7;
        root.rounds(2);
        Expect.expect("the focus a join left on its neighbour is given back",
            joining.tries === 1 && joining.moved !== undefined && root.backs(90) === old + 1,
            `${JSON.stringify(joining)} ${root.backs(90) - old}`);
    }

    // One on the right workspace in the wrong column is focused to move it
    // there: with niri leaving the focus on it and the column as it was,
    // it's given back.
    function columnMove() {
        Niri.windows = {
            "90": { id: 90, pid: 900, workspace_id: 6, opened: "kitty",
                layout: { pos_in_scrolling_layout: [1, 1] } },
            "7": { id: 7, pid: 70, workspace_id: 14, opened: "pi-session.7",
                layout: { pos_in_scrolling_layout: [1, 1] } },
            "9": { id: 9, pid: 90, workspace_id: 14, opened: "firefox",
                layout: { pos_in_scrolling_layout: [2, 1] } },
            "8": { id: 8, pid: 80, workspace_id: 14, opened: "pi-session.8",
                layout: { pos_in_scrolling_layout: [3, 1] } }
        };
        root.monitorHolds7();
        const shifted = root.keptAt(8, 2);
        root.reopened([Object.assign(root.keptAt(7, 1), { landed: true }), shifted]);
        Sessions.reopening.back = 90;
        const old = root.backs(90);
        root.rounds(1);
        Niri.current = 8;
        root.rounds(2);
        Expect.expect("the focus a column move took is given back while it's waited for",
            shifted.tries === 1 && shifted.moved !== undefined && root.backs(90) === old + 1,
            `${JSON.stringify(shifted)} ${root.backs(90) - old}`);
    }

    // One handed over quietly, which takes no focus, waited for after a
    // move that took it, with the focus on its window: none is given back
    // for it. The workspace it was sent to goes while it's waited for, so
    // it's judged again at once; then the clock is set back an hour, which
    // runs the wait out rather than holding it an hour.
    function quietly() {
        root.laptopHolds([7]);
        const quiet = Object.assign(root.keptAt(7, 1), { quiet: true });
        root.reopened([quiet]);
        Sessions.reopening.back = 90;
        Sessions.reopening.focused = true;
        Niri.current = 7;
        const before = root.movesOf(7);
        const backsBefore = root.backs(90);
        const said = () => `${root.movesOf(7) - before} moves, `
            + `${root.backs(90) - backsBefore} backs, ${JSON.stringify(Sessions.reopening)}`;
        root.rounds(3);
        Expect.expect("a quiet move is waited for, with no focus given back",
            root.movesOf(7) === before + 1 && root.backs(90) === backsBefore, said());
        root.workspacesAre([
            { id: 6, idx: 1, output: "Virtual-1", is_focused: true, active_window_id: 90 },
            { id: 10, idx: 1, output: "Virtual-2", active_window_id: 91 },
            { id: 18, idx: 2, output: "Virtual-2" }
        ]);
        root.rounds(1);
        const to = Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === 7).pop();
        Expect.expect("once the workspace it was sent to is gone, it's sent where it goes now",
            root.movesOf(7) === before + 2 && to.MoveWindowToWorkspace.reference?.Id === 18,
            said());
        root.rounds(2);
        Sessions.clockShift -= 3600000;
        root.rounds(1);
        Expect.expect("a clock set back runs the wait out", root.movesOf(7) === before + 3,
            said());
        root.rounds(1);
        Expect.expect("and settling ends", Sessions.reopening?.settling !== true, said());
    }

    // One niri moves, but not where it was sent, is moved again a round on
    // rather than waited for: first to another tile of its column, then to
    // another column.
    function landsElsewhere() {
        root.laptopHolds([7]);
        const off = root.keptAt(7, 1);
        root.reopened([off]);
        const before = root.movesOf(7);
        root.rounds(2);
        root.listsAt(7, 6, [2, 2]);
        root.rounds(1);
        Expect.expect("one niri moves to another tile is moved again a round on",
            root.movesOf(7) === before + 2 && off.tries === 2, JSON.stringify(off));
        root.rounds(1);
        root.listsAt(7, 6, [1, 2]);
        root.rounds(1);
        Expect.expect("and one niri moves to another column",
            root.movesOf(7) === before + 3 && off.tries === 3, JSON.stringify(off));
    }

    // One alone on a laptop workspace, sent to the monitor's empty one,
    // lands in the same column and tile there: the workspace alone says
    // niri moved it, so it's judged at once, held, not waited for.
    function movesAlone() {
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
        const alone = root.keptAt(7, 1);
        root.reopened([alone]);
        const before = root.movesOf(7);
        root.rounds(1);
        root.monitorHolds7();
        root.rounds(1);
        Expect.expect("one niri moved to the same place on another workspace is held at once",
            alone.landed === true && root.movesOf(7) === before + 1
                && Sessions.reopening?.settling !== true, JSON.stringify(alone));
    }

    // A move older than its span by settling's first look, as one asked as
    // its window opened, isn't waited on and costs nothing: the window is
    // moved again, and that move is waited for.
    function staleMove() {
        root.laptopHolds([7]);
        const old = root.keptAt(7, 1);
        root.reopened([old]);
        root.rounds(1);
        Sessions.clockShift += 9000;
        root.rounds(1);
        Expect.expect("a move never waited on, past its span, is moved again at no cost",
            old.tries === 2 && old.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0,
            `${JSON.stringify(old)} ${JSON.stringify(Sessions.reopening)}`);
        root.rounds(1);
        Expect.expect("and that move is waited for",
            old.tries === 2 && old.moved?.waiting === true, JSON.stringify(old));
    }

    // A window whose wait ran out, with tries left, isn't waited for again
    // as settling is asked again while it runs, as placeBehind asks it;
    // it is in a settling begun again, as when its screen is back.
    function waitsAgain() {
        root.laptopHolds([7]);
        const again = root.keptAt(7, 1);
        root.reopened([again]);
        root.rounds(2);
        Sessions.clockShift += 9000;
        root.rounds(1);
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
        root.rounds(1);
        Expect.expect("a settling begun again waits for it again",
            again.ranOut !== true && again.tries === 2 && Sessions.reopening?.settling === true
                && Sessions.settleTimer.running, JSON.stringify(again));
    }

    // A wait cut short as sessions are handed over, and settling begun
    // again past its span, isn't charged as run out: the window is moved
    // again, at no cost.
    function cutShort() {
        root.laptopHolds([7]);
        const cut = root.keptAt(7, 1);
        root.reopened([cut]);
        root.rounds(2);
        Sessions.reopening.settling = false;
        Sessions.clockShift += 9000;
        Sessions.settleReopened();
        Sessions.settleTimer.stop();
        root.rounds(1);
        Expect.expect("a wait cut short isn't charged as run out",
            cut.ranOut !== true && (Sessions.reopening.ranOutMs ?? 0) === 0 && cut.tries === 2,
            `${JSON.stringify(cut)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // Once a settling's waits that ran out come to 30 s, a window it moves
    // next isn't waited for; a settling begun again waits again.
    function withinAll() {
        root.laptopHolds([8, 7]);
        const first = root.keptAt(7, 1);
        const second = root.keptAt(8, 2);
        root.reopened([first, second]);
        // As though three windows' waits had run out before these.
        Sessions.reopening.ranOutMs = 24000;
        const said = () => `${JSON.stringify(first)} ${JSON.stringify(second)}`;
        root.rounds(2);
        Sessions.clockShift += 9000;
        root.rounds(3);
        Expect.expect("the first is moved three times, and the second once",
            first.tries === 3 && second.tries === 1 && second.moved !== undefined, said());
        root.rounds(1);
        Expect.expect("with 30 s of waits run out, the second is moved again the next round",
            second.tries === 2, said());
        Sessions.reopening.settling = false;
        Sessions.settleReopened();
        Sessions.settleTimer.stop();
        root.rounds(1);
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
