pragma ComponentBehavior: Bound
// Gives the focus back under Sessions (modules/quickshell/Sessions.qml) as
// sessions reopened while the monitor was gone are settled, with niri stood
// in (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml): the
// laptop's screen with Joel's window on its one workspace, and the monitor
// back with its two. While a move is waited for, the focus goes back only
// to the window Joel began in, while it's there, and only from a window the
// walk focused last, by a move, a join's neighbour or opening it there, and
// from it once, taking the keys from every window focused before it too;
// niri carrying out a focus the walk asked for is none of his. One he asked
// for by itself, handed over in time or late, is where he is: a wait gives
// back to it, the walk's end leaves him there, and he's followed out of it
// and back, but not as niri tells the walk's own focus of a place, on that
// workspace, or the screen's last for a number past it, up to where niri's
// last column is, unless the keys were there as it asked; nor behind the
// lock or into a window niri hasn't listed; opened behind the lock, it's
// neither that nor the walk's own. Back where he began, only the focuses asked after the one niri
// carried out are still owed. A walk notes where he is as it begins,
// as sessions join it and as it settles, but never in a window of its own,
// nor the next in a late one's, and a window once taken as his stays his; a
// walk kept idle owns none it placed, one let go owns only the window it
// left the keys in while they stay there, through the shell's own round
// trips and its landings until niri carries out its end's focus, unless he
// moved first, and one begun there gives the keys back there at its end
// alone; a closed window is
// forgotten, never focused; a twin put back is none it gives back from. It
// exits 0 once that holds, and otherwise 1, saying what didn't. How long
// each move is waited for is settled in
// sessions-reopen-waits-for-niri.qml beside it. Long because every case
// reads one walk through the same helpers and the two hand-overs that open
// sessions for real; what a walk owns and whom it follows (onlyItsOwn,
// followsHim, roundTrips, keptDone and those they call) is the part to move
// out next, into a case of its own.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "screens-cases.js" as ScreensCases

ShellRoot {
    id: root

    // What the case does at its next look: dock, read the screens, hand a
    // session over, then read what the walk made of it.
    property string stage: "docked"
    property int looks: 0
    // The walk's helpers (ScreensCases.walkCases), bound once the screens
    // are known: naming Sessions sooner would make it before docked asks it.
    property var cases: null
    // How each landing's end was said (Sessions.placeFocused), heard from
    // followsHim on.
    property var placesFocused: []
    property string focusedId: ""

    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })

    // Looked at every 100 ms, failing after 20 s still short of the end.
    function check() {
        root.looks += 1;
        try {
            if (root.looks > 200)
                Expect.fail(`still at ${root.stage}: ${JSON.stringify(Sessions.reopening)}`);
            switch (root.stage) {
            case "docked":
                root.dock();
                break;
            case "looked":
                root.looked();
                break;
            case "handed":
                root.handed();
                break;
            case "closing":
                root.closing();
                break;
            case "landing":
                root.landing();
                break;
            case "there":
                root.there();
                break;
            case "behind":
                root.behind();
                break;
            case "unsaid":
                root.unsaid();
                break;
            case "toldAfter":
                root.toldAfter();
                break;
            case "untold":
                root.untold();
                break;
            case "untoldLocked":
                root.untoldLocked();
                break;
            case "untoldPlaced":
                root.untoldPlaced();
                break;
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    function dock() {
        ScreensCases.docked(Sessions, Niri);
        root.stage = "looked";
    }

    function looked() {
        if (!ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor }))
            return;
        root.cases = ScreensCases.walkCases(Niri, Sessions);
        root.handOver();
    }

    // One session handed over to be focused by itself, with no place kept
    // and no home, as Joel's Reopen asks: reopenNext looks for its folder
    // with a real sh, so what it hands placeOpened is read once that's
    // answered. Its window is opened as the stand-in's spawn never does.
    function handOver() {
        root.cases.laptopHolds([]);
        Sessions.reopening = null;
        Sessions.leftOwn = [];
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        Niri.current = 90;
        Sessions.focusingAlone = [];
        Sessions.leftWhenFocused = null;
        // A portal the boot before kept open waits for his press through this walk and
        // its end (Sessions.portalPressed).
        Sessions.portalWords = ["portal", "--hold", "--wait"];
        Sessions.portalsDue = [{ cell: "OUTRCH", output: "Virtual-2", workspace: 1, column: 2,
            tile: 1 }];
        Sessions.reopenHere([{ id: "s-50", cwd: "/", focused: true }], () => {}, () => null, "",
            () => [], false, null);
        root.stage = "handed";
    }

    function handed() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        root.stage = "done";
        Expect.expect("one he asked for by itself is waited for as asked and focusing",
            waiting.asked === true && waiting.focuses === true
                && Sessions.reopening.focused === false, JSON.stringify(Sessions.reopening));
        const portals = () => Niri.spawns.filter(one => one.endsWith(" portal --hold --wait "
            + "-- OUTRCH"));
        Expect.same("a portal the boot before kept open is opened by no walk as it goes",
            [portals().length, Sessions.portalsDue.length], [0, 1]);
        root.cases.laptopHolds([50]);
        waiting.opened = 50;
        Sessions.placeOpened();
        Sessions.settleTimer.stop();
        Expect.expect("as it opens, it's where he is: the walk gives back to it",
            Sessions.reopening?.began === 50 && Sessions.reopening?.back === 50
                && !(Sessions.reopening?.focusedBy ?? []).includes(50),
            JSON.stringify(Sessions.reopening));
        const acts = Niri.acts.length;
        root.cases.rounds(1);
        Expect.expect("and the walk's end leaves him in it, not the window he began in",
            Sessions.reopening === null
                && Niri.acts.slice(acts).every(act => act.FocusWindow === undefined),
            JSON.stringify(Niri.acts.slice(acts)));
        Expect.same("nor as the walk ends: it waits for his press on the Portal",
            [portals().length, Sessions.portalsDue.length], [0, 1]);
        Expect.same("which opens it again, once, on its cell",
            [Sessions.portalPressed("portal"), portals().length, Sessions.portalsDue.length],
            [true, 1, 0]);
        Sessions.goingTo = null;
        Sessions.portalWords = null;
        root.givesBack();
        root.handOverClosed();
    }

    // Acts niri was asked for before the last hand-over began.
    property int actsBefore: 0

    // Another handed over the same way, the window Joel began in closed
    // while its folder is looked for: as it opens, niri isn't asked to
    // focus a window that's gone.
    function handOverClosed() {
        root.cases.laptopHolds([]);
        Sessions.reopening = null;
        Sessions.leftOwn = [];
        Niri.current = 90;
        Sessions.focusingAlone = [];
        Sessions.leftWhenFocused = null;
        root.actsBefore = Niri.acts.length;
        Sessions.reopenHere([{ id: "s-51", cwd: "/", focused: true }], () => {}, () => null,
            "", () => [], false, null);
        const left = Object.assign({}, Niri.windows);
        delete left["90"];
        Niri.windows = left;
        root.stage = "closing";
    }

    function closing() {
        if (!Sessions.reopening?.waiting)
            return;
        Expect.expect("a window closed before one opens is never focused for it",
            Sessions.reopening.back === 90
                && Niri.acts.slice(root.actsBefore).every(act => act.FocusWindow?.id !== 90),
            JSON.stringify(Niri.acts.slice(root.actsBefore)));
        root.handOverKept();
    }

    // One more handed over with its place kept on the monitor, which niri
    // stops listing workspaces on while its folder is looked for, so no
    // workspace takes it: its place is focused first, on the screen in use,
    // and where that lands is the walk's own doing (followJoel). Kept at
    // `workspace`, on a laptop holding Joel's and niri's empty last one,
    // with the walk's focuses in flight `focusing`.
    function handOverKept(workspace = 3, stage = "landing", id = "s-52", focusing = []) {
        root.cases.laptopHolds([]);
        Sessions.reopening = null;
        Sessions.leftOwn = [];
        Niri.current = 90;
        Sessions.focusingAlone = [];
        Sessions.leftWhenFocused = null;
        root.actsBefore = Niri.acts.length;
        Sessions.reopenHere([{ id, cwd: "/" }], () => {}, () => ({
            output: "Virtual-2", screen: "Gull Wide 2", workspace, column: 1, tile: 1,
            away: null }), "", () => [], false, null);
        Sessions.reopening.focusing = focusing;
        Niri.workspaces = { "6": Niri.workspaces["6"], "17": { id: 17, idx: 2,
            output: "Virtual-1", "is_focused": false } };
        root.stage = stage;
    }

    function landing() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Expect.expect("one with no workspace to open on lands on the screen in use's",
            waiting.focuses === true && waiting.landsOn?.output === "Virtual-1"
                && waiting.landsOn?.workspace === 3, JSON.stringify(waiting));
        const asks = Niri.acts.slice(root.actsBefore);
        Expect.expect("asking niri for that workspace's number, then its last column",
            JSON.stringify(asks.slice(-2)) === JSON.stringify([
                { FocusWorkspace: { reference: { Index: 3 } } }, { FocusColumnLast: {} }])
                && !asks.some(act => act.FocusMonitor !== undefined), JSON.stringify(asks));
        // niri takes a number past the screen's last workspace to that
        // last one, the empty one it keeps there.
        Niri.workspaces["6"]["is_focused"] = false;
        Niri.workspaces["17"]["is_focused"] = true;
        Niri.current = null;
        Expect.expect("so niri's empty last one, the number past it, is where it lands",
            waiting.landsOn.told === true, JSON.stringify(Sessions.reopening));
        root.placesFocused = [];
        root.handOverKept(1, "there", "s-53", [91]);
    }

    // Kept at the number of Joel's own workspace, his window its last
    // column: the keys are there as it asks, so niri has nothing to tell,
    // nor for the ask of a window it no longer lists, so it's said at once.
    function there() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Expect.expect("one landing where the keys are already is told as it's asked",
            waiting.landsOn?.told === true && waiting.landsOn.before.length === 0,
            JSON.stringify(waiting));
        Expect.expect("and said once, as it's asked, behind an ask niri can't carry out",
            JSON.stringify(root.placesFocused) === '["the keys there already"]'
                && root.focusedId === "s-53",
            JSON.stringify([root.placesFocused, root.focusedId]));
        root.placesFocused = [];
        root.handOverKept(1, "behind", "s-54", [90, 92]);
        root.listElsewhere();
    }

    // Window 92 on another workspace niri lists, past the laptop's empty
    // last, as the monitor still lists none to keep the place on.
    function listElsewhere() {
        Niri.windows = Object.assign({}, Niri.windows, { "92": { id: 92, pid: 920,
            "workspace_id": 14, opened: "kitty", layout: { "pos_in_scrolling_layout": [1, 1] } } });
        Niri.workspaces = Object.assign({}, Niri.workspaces, { "14": { id: 14, idx: 3,
            output: "Virtual-1", "is_focused": false } });
    }

    // The same behind an ask of the window the keys are in, spent as one
    // niri tells nothing for, and one of a window niri lists elsewhere:
    // that one moves the keys first, so the landing is said only as niri
    // tells its own asks bring them back.
    function behind() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Expect.expect("behind an ask niri will carry out, it's told but not said yet",
            waiting.landsOn?.told === true && JSON.stringify(waiting.landsOn.before) === "[92]"
                && root.placesFocused.length === 0,
            JSON.stringify([waiting, root.placesFocused]));
        Niri.current = 92;
        Niri.current = 90;
        Expect.expect("and is said once, as niri tells its own asks bring the keys back",
            JSON.stringify(root.placesFocused) === '["niri told its last column"]'
                && root.focusedId === "s-54",
            JSON.stringify([root.placesFocused, root.focusedId]));
        root.placesFocused = [];
        root.handOverKept(1, "unsaid", "s-55", [90, 92]);
        root.listElsewhere();
    }

    // The same, its earlier ask never told, as when its window closes on
    // the way: given up on, the wait says its landing as it ends.
    function unsaid() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Expect.expect("behind an ask niri never tells, it's told but not said yet",
            waiting.landsOn?.told === true && root.placesFocused.length === 0,
            JSON.stringify([waiting, root.placesFocused]));
        Sessions.patienceTimer.stop();
        Sessions.patienceTimer.triggered();
        Expect.expect("and is said as its wait ends, with the ask it was still behind",
            JSON.stringify(root.placesFocused)
                === '["the keys there already, said as its wait ended, behind window 92"]'
                && root.focusedId === "s-55",
            JSON.stringify([root.placesFocused, root.focusedId]));
        root.placesFocused = [];
        root.handOverKept(1, "toldAfter", "s-57", [90, 92]);
        root.listElsewhere();
    }

    // The same, told and waiting on 92, with an ask after its own carried
    // out first: that ask ends what it waits on, and its line says how it
    // was told, not that the later ask put the keys there. Said, its wait
    // ending says nothing more.
    function toldAfter() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Sessions.reopening.focusing = [95];
        Niri.current = 95;
        Expect.expect("an ask after its own, carried out, says it as it was told",
            JSON.stringify(root.placesFocused) === '["the keys there already"]'
                && root.focusedId === "s-57",
            JSON.stringify([root.placesFocused, root.focusedId, Sessions.reopening]));
        Sessions.patienceTimer.stop();
        Sessions.patienceTimer.triggered();
        Expect.expect("and its wait ending says it no more",
            JSON.stringify(root.placesFocused) === '["the keys there already"]',
            JSON.stringify(root.placesFocused));
        root.placesFocused = [];
        Sessions.placeLeftUntold.connect((id, line) => {
            root.leftUntold = root.leftUntold.concat([id]);
            root.untoldLines = root.untoldLines.concat([line]);
        });
        root.handOverKept(3, "untold", "s-56");
    }

    // Landings whose wait ended never told (placeLeftUntold).
    property var leftUntold: []
    property var untoldLines: []

    // One whose place niri never tells: its wait ending says so, and says
    // no landing.
    function untold() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Expect.expect("one niri hasn't told yet is waited on",
            waiting.landsOn?.told !== true, JSON.stringify(waiting));
        Sessions.patienceTimer.stop();
        Sessions.patienceTimer.triggered();
        Expect.expect("and its wait ending says it was never told, and no landing",
            JSON.stringify(root.leftUntold) === '["s-56"]' && root.placesFocused.length === 0,
            JSON.stringify([root.leftUntold, root.placesFocused]));
        root.handOverKept(3, "untoldLocked", "s-58");
        root.listElsewhere();
    }

    // The same, its window opened behind the lock: its wait ends as the
    // window is put behind, and says so then.
    function untoldLocked() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        Sessions.behindTheLock = true;
        waiting.opened = 92;
        Sessions.placeOpened();
        Sessions.behindTheLock = false;
        Expect.expect("one opened behind the lock untold says so as its wait ends",
            JSON.stringify(root.leftUntold) === '["s-56","s-58"]'
                && root.placesFocused.length === 0,
            JSON.stringify([root.leftUntold, root.placesFocused, Sessions.reopening]));
        root.handOverKept(3, "untoldPlaced", "s-59", [90, 92]);
        root.listElsewhere();
    }

    // And opened where it's kept, the monitor's third workspace, so placed
    // as held there: said as it's placed, with the ask the walk left it
    // behind, a window niri lists elsewhere.
    function untoldPlaced() {
        const waiting = Sessions.reopening?.waiting;
        if (!waiting)
            return;
        // The lock let go again, as the last stage's left it held.
        Sessions.lockLetGo = true;
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "19": { id: 19, idx: 3, output: "Virtual-2", "is_focused": false } });
        Niri.windows = Object.assign({}, Niri.windows, { "93": { id: 93, pid: 930,
            "workspace_id": 19, opened: "kitty", layout: { "pos_in_scrolling_layout": [1, 1] } } });
        const behind = JSON.stringify(waiting.landsOn?.before);
        waiting.opened = 93;
        Sessions.placeOpened();
        Expect.expect("one placed untold says so as its wait ends, and what it was behind",
            behind === "[92]" && JSON.stringify(root.leftUntold) === '["s-56","s-58","s-59"]'
                && root.untoldLines[2] === "sessions: s-59's place not told focused as its "
                    + "wait ended, behind window 92"
                && root.placesFocused.length === 0 && Sessions.reopening.waiting === null,
            JSON.stringify([behind, root.leftUntold, root.untoldLines, root.placesFocused,
                Sessions.reopening]));
        Qt.exit(0);
    }

    function givesBack() {
        root.givesUp();
        root.keepsHisWindow();
        root.openedFocused();
        root.askedStays();
        root.followsHim();
        root.beganNowhere();
        root.beginsWhereHeIs();
        root.onlyItsOwn();
        root.earlierIsHis();
        root.earlierFocus();
        root.fromNeighbour();
        root.neighbourBegan();
        root.columnMove();
        root.closedBegan();
        root.closedForgotten();
        root.twinPutBack();
        root.roundTrips();
        console.log("a reopening gives back only the focus it took, to the window Joel is in");
    }

    // One that niri never moves, kept before one that opened where it
    // goes. While it's waited for, a window Joel goes to that no move
    // focused stays his, a session's among them; with the focus on the
    // window the move focused, his own is given it back, once; and his is
    // focused again after the later tries, a round apart once 8 s are past.
    function givesUp() {
        const cases = root.cases;
        cases.laptopHolds([7, 8, 95]);
        const stuck = cases.keptAt(7, 1);
        const landed = Object.assign(cases.keptAt(8, 2), { landed: true });
        cases.reopened([stuck, landed]);
        Sessions.reopening.back = 90;
        const before = cases.movesOf(7);
        const old = cases.backs(90);
        const said = () => `${cases.movesOf(7) - before} moves, ${cases.backs(90) - old} backs, `
            + JSON.stringify(Sessions.reopening);
        cases.rounds(1);
        Niri.current = 95;
        cases.rounds(2);
        Expect.expect("a window of his own Joel went to meanwhile keeps the focus",
            cases.movesOf(7) === before + 1 && cases.backs(90) === old, said());
        Niri.current = 8;
        cases.rounds(2);
        Expect.expect("and so does a session's no move focused",
            cases.movesOf(7) === before + 1 && cases.backs(90) === old, said());
        // niri carries out the move's focus, and not the move.
        Niri.current = 7;
        cases.rounds(3);
        Expect.expect("once the move has the focus, his window has it back, asked once",
            cases.movesOf(7) === before + 1 && cases.backs(90) === old + 1, said());
        Sessions.clockShift += 9000;
        cases.rounds(1);
        Expect.expect("after 9 s it's moved again", cases.movesOf(7) === before + 2, said());
        cases.rounds(2);
        const last = Niri.acts[Niri.acts.length - 1];
        Expect.expect("its later tries come a round apart, and settling ends after the last",
            cases.movesOf(7) === before + 3 && stuck.tries === 3
                && Sessions.reopening?.settling !== true, said());
        Expect.expect("his window is focused after the last move",
            last.FocusWindow?.id === 90 && cases.backs(90) === old + 2, JSON.stringify(last));
    }

    // A session's window none of the walk's moves focused has the focus
    // through settling, a wait among it: it isn't taken for his, nothing
    // is focused while it's waited for, and the window Joel was in when
    // the walk began is the one focused at the end.
    function keepsHisWindow() {
        const cases = root.cases;
        cases.laptopHolds([7, 50]);
        cases.reopened([cases.keptAt(7, 1)]);
        Sessions.reopening.back = 90;
        Sessions.reopening.focused = true;
        Niri.current = 50;
        const acts = Niri.acts.length;
        cases.rounds(1);
        const asked = Niri.acts.length;
        cases.rounds(2);
        Expect.expect("while a move is waited for, nothing is focused from it",
            Niri.acts.length === asked && asked > acts, JSON.stringify(Niri.acts.slice(acts)));
        cases.monitorHolds7();
        cases.rounds(1);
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
        const cases = root.cases;
        cases.laptopHolds([7, 8, 50]);
        cases.reopened([]);
        Expect.expect("one opened beside Joel isn't noted as the walk's focus",
            !root.opens50({}), JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Expect.expect("nor one he asked for by itself",
            !root.opens50({ focuses: true, asked: true }), JSON.stringify(Sessions.reopening));
        const first = Object.assign(cases.keptAt(7, 1), { quiet: true });
        const later = Object.assign(cases.keptAt(8, 2), { quiet: true });
        cases.reopened([first, later]);
        Expect.expect("one opened where its place was focused is",
            root.opens50({ focuses: true }), JSON.stringify(Sessions.reopening));
        Sessions.reopening.back = 90;
        Niri.current = 50;
        const old = cases.backs(90);
        cases.rounds(3);
        Expect.expect("the keys one opened with are given back while a move is waited for",
            cases.backs(90) === old + 1, JSON.stringify(Sessions.reopening));
        cases.monitorHolds7();
        Niri.current = 50;
        cases.rounds(3);
        Expect.expect("once: gone back into it while the next is waited for, he stays",
            later.moved !== undefined && cases.backs(90) === old + 1,
            `${JSON.stringify(later)} ${JSON.stringify(Sessions.reopening)}`);
    }

    // One he asked for by itself, opened while another is still to be
    // moved, is where he is: the move's focus is given back to it, and the
    // walk's end leaves him there rather than in the window he began in.
    function askedStays() {
        const cases = root.cases;
        cases.laptopHolds([7, 50]);
        cases.reopened([cases.keptAt(7, 1)]);
        // An earlier move took the focus, so the walk's end would focus.
        Sessions.reopening.focused = true;
        Sessions.reopening.focusedBy = [7];
        root.opens50({ focuses: true, asked: true });
        Expect.expect("one he asked for is where the walk now begins",
            Sessions.reopening.began === 50 && Sessions.reopening.back === 50
                && Sessions.reopening.focused === false
                && Sessions.reopening.focusedBy.length === 0, JSON.stringify(Sessions.reopening));
        Niri.current = 50;
        const old = cases.backs(90);
        const back = cases.backs(50);
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("a wait gives the keys the move took back to it",
            cases.backs(50) === back + 1 && cases.backs(90) === old,
            JSON.stringify(Niri.acts.slice(-3)));
        Niri.current = 50;
        cases.monitorHolds7();
        const ending = Niri.acts.length;
        cases.rounds(1);
        Expect.expect("and the walk's end leaves him in it, asking niri for nothing",
            Sessions.reopening === null
                && Niri.acts.slice(ending).every(act => act.FocusWindow === undefined),
            JSON.stringify(Niri.acts.slice(ending)));
        cases.laptopHolds([7, 50]);
        cases.reopened([cases.keptAt(7, 1)]);
        root.opens50({ focuses: true, asked: true });
        Niri.current = 50;
        Niri.current = 90;
        Expect.expect("gone back to his own window, he's followed out of it",
            Sessions.reopening.began === 90 && Sessions.reopening.back === 90,
            JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false, asked: true, focuses: true }];
        root.lists60();
        Niri.current = 60;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        Expect.expect("one he asked for that came late is where he is too",
            Sessions.reopening?.began === 60, JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false, asked: true, focuses: true }];
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        Expect.expect("but not one that came late behind the lock, as in time",
            Sessions.reopening?.began === 90 && Sessions.reopening?.back !== 60
                && (Sessions.reopening?.askedFor ?? null) === null,
            JSON.stringify(Sessions.reopening));
        Sessions.behindTheLock = false;
        Sessions.lockGone();
        Sessions.settleTimer.stop();
    }

    // Window 61 as niri lists it: a terminal of Joel's on the laptop.
    function lists61() {
        Niri.windows = Object.assign({}, Niri.windows, { "61": { id: 61, pid: 610,
            workspace_id: 6, opened: "kitty", layout: { pos_in_scrolling_layout: [6, 1] } } });
    }

    // One he asked for by itself is followed wherever he goes that's none
    // of the walk's own, out of it and back, to an empty workspace too, and
    // while the next session's window is waited for; not as niri tells the
    // walk's own focus of that one's place, on niri's last for a number
    // past it, as niri lists them then, up to that workspace's last column,
    // a floating one when one is active and none is told further right, an
    // empty workspace from another, or the shell's own focus carried out
    // there, any asked before them, in turn and twice where asked twice,
    // spent once niri tells it, nor into a window it placed, nor one niri
    // hasn't listed until it's listed as none of its own; and a wait then
    // gives back to where he went.
    function followsHim() {
        const cases = root.cases;
        cases.laptopHolds([7, 50, 95]);
        cases.listsAt(96, 14, [1, 1]);
        cases.listsAt(95, 14, [2, 1]);
        cases.listsAt(91, 10, [1, 1]);
        // Beside the monitor's two, an empty third, and the laptop's second
        // and third, the second holding 98 and the third empty.
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "18": { id: 18, idx: 2, output: "Virtual-1", "active_window_id": 98 },
            "19": { id: 19, idx: 3, output: "Virtual-2" },
            "20": { id: 20, idx: 3, output: "Virtual-1" } });
        cases.listsAt(98, 18, [1, 1]);
        // The workspace in front, which no window says when none is focused.
        const front = id => {
            Object.values(Niri.workspaces).forEach(one => {
                one["is_focused"] = one.id === id;
            });
        };
        // The monitor is the screen in use, where a place is focused.
        front(10);
        cases.reopened([cases.keptAt(7, 1)]);
        root.opens50({ focuses: true, asked: true });
        Niri.current = 50;
        // Its place focused on the monitor's second workspace, whose last
        // column holds 95, or another of its numbers.
        const landing = (workspace = 2) => ({ classed: "pi-session.70",
            at: cases.keptAt(70, 1).at, opened: null, said: false, focuses: true,
            asked: false, landsOn: { output: "Virtual-2", workspace, told: false },
            away: null, kept: null, quiet: false, quest: "", from: "", id: "s-70",
            orchestratedBy: "" });
        Sessions.reopening.waiting = landing();
        const at = (began, back) => Sessions.reopening.began === began
            && Sessions.reopening.back === back;
        Niri.current = 96;
        Expect.expect("niri telling that workspace's active window first isn't where he went",
            at(50, 50), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Expect.expect("nor its last column, where the walk's focus of the next one's place lands",
            at(50, 50), JSON.stringify(Sessions.reopening));
        Niri.current = 7;
        Expect.expect("nor a window it placed", at(50, 50), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Expect.expect("but going there once that's told is, whenever the wait ends", at(95, 95),
            JSON.stringify(Sessions.reopening));
        front(19);
        Sessions.reopening.waiting = landing(3);
        Niri.current = null;
        Expect.expect("nor no window on an empty one it lands on", at(95, 95),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.waiting = landing();
        front(10);
        Niri.current = 91;
        Expect.expect("while another workspace on that screen is where he went", at(91, 91),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.waiting = landing();
        front(18);
        Niri.current = 98;
        Expect.expect("and so is that workspace's number on another screen", at(98, 98),
            JSON.stringify(Sessions.reopening));
        front(20);
        Niri.current = null;
        Expect.expect("and no window on another workspace", at(null, null),
            JSON.stringify(Sessions.reopening));
        front(14);
        Niri.current = 95;
        Expect.expect("which ends no landing, so niri telling it after is still the walk's",
            at(null, null), JSON.stringify(Sessions.reopening));
        // With the keys already where it lands as it asks, niri has no move
        // to tell, so it's over at once.
        Niri.current = 91;
        front(14);
        Niri.current = 95;
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2) });
        Niri.current = 96;
        Expect.expect("with the keys already in its last column, his next move there is his",
            at(96, 96), JSON.stringify(Sessions.reopening));
        front(19);
        Niri.current = null;
        Expect.expect("as no window on an empty one it lands on is told already",
            Sessions.landsOnFor(3)?.told === true && Sessions.landsOnFor(2)?.told === false,
            JSON.stringify(Sessions.landsOnFor(3)));
        // A number past the monitor's last is niri's last, its empty
        // third, even one listed only after it's asked.
        front(10);
        Niri.current = 91;
        const third = Niri.workspaces["19"];
        const spaces = Object.assign({}, Niri.workspaces);
        delete spaces["19"];
        Niri.workspaces = spaces;
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(5, Sessions.reopening) });
        Niri.workspaces = Object.assign({}, Niri.workspaces, { "19": third });
        const told = () => Sessions.reopening.waiting.landsOn.told === true;
        Sessions.placeFocused.connect((id, how) => {
            root.placesFocused = root.placesFocused.concat([how]);
            root.focusedId = id;
        });
        front(19);
        Niri.current = null;
        Expect.expect("a number past the last lands on the last niri lists as it tells it",
            at(91, 91) && told(), JSON.stringify(Sessions.reopening));
        // With floating windows there, niri's last column is the one
        // furthest right of them, where the shell is told where they sit.
        front(10);
        Niri.current = 91;
        const floats = x => ({ "pos_in_scrolling_layout": null,
            "tile_pos_in_workspace_view": [x, 0] });
        const floating = (at93, at94, at97) => {
            const windows = Object.assign({}, Niri.windows, {
                "93": { id: 93, pid: 930, "workspace_id": 14, opened: "kitty", layout: at93 },
                "94": { id: 94, pid: 940, "workspace_id": 14, opened: "kitty", layout: at94 },
                "97": { id: 97, pid: 970, "workspace_id": 14, opened: "kitty", layout: at97 } });
            if (at97 === undefined)
                delete windows["97"];
            Niri.windows = windows;
        };
        const untold = { "pos_in_scrolling_layout": null };
        for (const [at93, at94, which] of [[floats(500), untold, "its own"],
            [untold, floats(-100), "another's"]]) {
            floating(at93, at94);
            Sessions.reopening.waiting = landing();
            front(14);
            Niri.current = 94;
            Expect.expect(`a floating window there ends it with ${which} place untold`,
                at(91, 91) && told(), JSON.stringify(Sessions.reopening));
            front(10);
            Niri.current = 91;
        }
        // One told further right says it's no last column, whatever's
        // untold; an untold one may be niri's furthest right.
        floating(floats(500), floats(100), untold);
        Sessions.reopening.waiting = landing();
        front(14);
        Niri.current = 94;
        Expect.expect("one with another told further right is the walk's, another's place untold",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 97;
        Expect.expect("and the untold one ends it", at(91, 91) && told(),
            JSON.stringify(Sessions.reopening));
        front(10);
        Niri.current = 91;
        floating(floats(500), floats(100));
        Sessions.reopening.waiting = landing();
        front(14);
        Niri.current = 94;
        Expect.expect("a floating window there left of another is still the walk's",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 93;
        Expect.expect("and the one furthest right ends it", at(91, 91) && told(),
            JSON.stringify(Sessions.reopening));
        Niri.current = 96;
        Expect.expect("so his move after is his", at(96, 96), JSON.stringify(Sessions.reopening));
        const windows = Object.assign({}, Niri.windows);
        delete windows["93"];
        delete windows["94"];
        delete windows["97"];
        Niri.windows = windows;
        // A focus the shell asked after the landing's own, carried out in
        // its last column, says niri carried those out before it.
        front(10);
        Niri.current = 91;
        Sessions.reopening.waiting = landing();
        Sessions.reopening.focusing = [95];
        front(14);
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("a focus it asked landing in its last column ends it", at(96, 96),
            JSON.stringify(Sessions.reopening));
        // One asked before them, still to be carried out with the keys
        // there as it asks, is where they move from, and the landing's
        // end is said only as niri tells it.
        Niri.current = 95;
        root.placesFocused = [];
        Sessions.reopening.focusing = [91];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(10);
        Niri.current = 91;
        front(14);
        Niri.current = 96;
        Expect.expect("and one asked before them, carried out elsewhere, leaves it the walk's",
            at(95, 95) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("till niri tells its last column", at(96, 96),
            JSON.stringify(Sessions.reopening));
        Expect.expect("and only then is it said",
            JSON.stringify(root.placesFocused) === '["niri told its last column"]'
                && root.focusedId === String(Sessions.reopening.waiting.id),
            JSON.stringify([root.placesFocused, root.focusedId]));
        // From one empty workspace to another niri tells no focus, so the
        // workspace in front tells that landing.
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "21": { id: 21, idx: 4, output: "Virtual-2" } });
        front(21);
        Niri.current = null;
        Sessions.reopening.focusing = [90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(3, Sessions.reopening) });
        Sessions.reopening.focusing = [];
        front(19);
        Niri.revision++;
        Sessions.reopening.focusing = [90];
        front(6);
        Niri.current = 90;
        front(10);
        Niri.current = 91;
        front(19);
        Niri.current = null;
        Expect.expect("and one on an empty one, from another, is told by which is in front",
            at(null, null), JSON.stringify(Sessions.reopening));
        // From an empty one to one with windows, niri counts the workspace
        // before it follows the keys, which tell it.
        Sessions.reopening.waiting = landing();
        const active = Niri.workspaces["14"]["active_window_id"];
        Niri.workspaces["14"]["active_window_id"] = 96;
        front(14);
        Niri.revision++;
        Niri.current = 96;
        Expect.expect("and from one to a workspace with windows, its window in front tells it",
            at(null, null) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Niri.workspaces["14"]["active_window_id"] = active;
        // Told by niri, every focus the shell asked before it is spent, so
        // one asked again later leaves it told.
        front(10);
        Niri.current = 91;
        Sessions.reopening.focusing = [90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        Sessions.reopening.focusing = [];
        front(14);
        Niri.current = 95;
        Sessions.reopening.focusing = [90];
        front(6);
        Niri.current = 90;
        front(14);
        Niri.current = 96;
        Expect.expect("one it asked before, carried out after niri told it, leaves it told",
            at(96, 96), JSON.stringify(Sessions.reopening));
        // One carried out passes those asked before it, as niri carries
        // them out in order.
        front(10);
        Niri.current = 91;
        Sessions.reopening.focusing = [90, 95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        Sessions.reopening.focusing = [90];
        front(6);
        Niri.current = 90;
        front(14);
        Niri.current = 96;
        Expect.expect("and one asked before that one, carried out after, leaves it told too",
            at(96, 96), JSON.stringify(Sessions.reopening));
        // One asked after the landing's own, told in its last column,
        // spends those asked before them too.
        front(10);
        Niri.current = 91;
        Sessions.reopening.focusing = [90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        Sessions.reopening.focusing = [95];
        front(14);
        Niri.current = 95;
        Sessions.reopening.focusing = [90];
        front(6);
        Niri.current = 90;
        front(14);
        Niri.current = 96;
        Expect.expect("one asked after them, told in its last column, spends those asked before",
            at(96, 96), JSON.stringify(Sessions.reopening));
        // A window asked twice, with another between, is two asks niri
        // carries out, so the landing's own are still to come after both.
        front(10);
        Niri.current = 91;
        root.placesFocused = [];
        Sessions.reopening.focusing = [95, 90, 95, 90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        for (const [space, id] of [[14, 95], [6, 90], [14, 95], [6, 90]]) {
            front(space);
            Niri.current = id;
        }
        front(14);
        Niri.current = 96;
        Expect.expect("one asked twice before them, carried out twice, leaves the walk's to come",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("till niri tells it", at(96, 96), JSON.stringify(Sessions.reopening));
        Expect.expect("and how it ended is said once, as it ends",
            JSON.stringify(root.placesFocused) === '["niri told its last column"]',
            JSON.stringify(root.placesFocused));
        // Those asked with no walk running were asked before the walk's,
        // so carrying one out passes none of the walk's.
        front(10);
        Niri.current = 91;
        Sessions.focusingAlone = [95];
        Sessions.reopening.focusing = [90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        front(6);
        Niri.current = 90;
        front(14);
        Niri.current = 96;
        Expect.expect("one asked alone, then the walk's, carried out in turn, leaves it the walk's",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("till niri tells that", at(96, 96), JSON.stringify(Sessions.reopening));
        // One asked alone and by the walk since is carried out first as
        // the alone ask, so the walk's of it is still to come.
        front(10);
        Niri.current = 91;
        Sessions.focusingAlone = [95];
        Sessions.reopening.focusing = [90, 95, 90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        for (const [space, id] of [[14, 95], [6, 90], [14, 95], [6, 90]]) {
            front(space);
            Niri.current = id;
        }
        front(14);
        Niri.current = 96;
        Expect.expect("one asked alone and by the walk, carried out as each, leaves it the walk's",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("till niri tells it once more", at(96, 96),
            JSON.stringify(Sessions.reopening));
        // A focus in neither list ends them, and what the landing waits on
        // before its own asks with them.
        front(10);
        Niri.current = 91;
        Sessions.reopening.focusing = [95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(18);
        Niri.current = 98;
        Expect.expect("a focus in neither list ends what the landing waits on",
            Sessions.reopening.waiting.landsOn.before.length === 0
                && Sessions.reopening.focusing.length === 0 && at(98, 98) && !told(),
            JSON.stringify(Sessions.reopening));
        // Told while an ask before it was to come, then cut short by a
        // focus in neither list, it's said as that ends it.
        front(10);
        Niri.current = 91;
        root.placesFocused = [];
        Sessions.reopening.focusing = [95, 90];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        Expect.expect("one told with an ask before it to come is not said yet",
            told() && root.placesFocused.length === 0, JSON.stringify(root.placesFocused));
        front(18);
        Niri.current = 98;
        Expect.expect("and is said as a focus in neither list ends it",
            JSON.stringify(root.placesFocused)
                === '["a focus the shell asked put the keys there"]',
            JSON.stringify(root.placesFocused));
        // A window asked twice running is moved to once: niri tells
        // nothing for the second, as the keys are there, so it's spent
        // with the first, in either list or from one into the other.
        front(10);
        Niri.current = 91;
        root.placesFocused = [];
        Sessions.reopening.focusing = [95, 95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        Expect.expect("a window asked twice running is spent as one",
            told() && Sessions.reopening.focusing.length === 0
                && JSON.stringify(root.placesFocused)
                    === '["a focus the shell asked put the keys there"]',
            JSON.stringify([Sessions.reopening, root.placesFocused]));
        front(10);
        Niri.current = 91;
        Sessions.focusingAlone = [95];
        Sessions.reopening.focusing = [95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        Expect.expect("and one asked alone and by the walk next, too",
            told() && Sessions.reopening.focusing.length === 0
                && Sessions.focusingAlone.length === 0, JSON.stringify(Sessions.reopening));
        front(10);
        Niri.current = 91;
        Sessions.focusingAlone = [95, 95];
        Sessions.reopening.focusing = [95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(14);
        Niri.current = 95;
        Expect.expect("and one asked alone twice running, then by the walk",
            told() && Sessions.reopening.focusing.length === 0
                && Sessions.focusingAlone.length === 0, JSON.stringify(Sessions.reopening));
        // Asked after focuses on other screens, it lands on the screen of
        // the last niri carries out, or where the keys are if it carries
        // out none, so it's the walk's on any of them: here one earlier
        // than the last, which niri finds nothing to do for.
        front(6);
        Niri.current = 90;
        Sessions.reopening.focusing = [98, 91];
        const last = Sessions.landsOnFor(2, Sessions.reopening);
        Sessions.reopening.focusing = [91, 98];
        const across = Sessions.landsOnFor(2, Sessions.reopening);
        Expect.expect("a landing asked after focuses on other screens may land on any of them",
            [across, last].every(on => on.outputs.includes(Niri.workspaces["10"].output)
                && on.outputs.includes(Niri.workspaces["6"].output)),
            JSON.stringify([across, last]));
        Sessions.reopening.waiting = Object.assign(landing(), { landsOn: across });
        const was = JSON.stringify([Sessions.reopening.began, Sessions.reopening.back]);
        front(10);
        Niri.current = 91;
        front(14);
        Niri.current = 96;
        Niri.current = 95;
        Expect.expect("and niri telling it there is the walk's",
            told() && JSON.stringify([Sessions.reopening.began, Sessions.reopening.back]) === was,
            JSON.stringify(Sessions.reopening));
        Niri.current = 96;
        Expect.expect("so his move after is his", at(96, 96), JSON.stringify(Sessions.reopening));
        // A number past the screen's last lands on that screen's own last.
        front(6);
        Niri.current = 90;
        Sessions.reopening.focusing = [91];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(4, Sessions.reopening) });
        front(10);
        Niri.current = 91;
        front(21);
        Niri.current = null;
        Expect.expect("one past the screen's last is told on that screen's own last", told(),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.waiting = null;
        // The empty thirds go, as a place is taken from the monitor's first.
        const workspaces = Object.assign({}, Niri.workspaces);
        delete workspaces["19"];
        delete workspaces["20"];
        delete workspaces["21"];
        Niri.workspaces = workspaces;
        front(6);
        Niri.current = 90;
        Expect.expect("gone to his own window while the next opens, he's followed out",
            at(90, 90), JSON.stringify(Sessions.reopening));
        Niri.current = 50;
        Expect.expect("and back into the one he asked for", at(50, 50),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.waiting = null;
        Niri.current = null;
        Expect.expect("and to an empty workspace, where nothing is given back", at(null, null),
            JSON.stringify(Sessions.reopening));
        Niri.current = 61;
        Expect.expect("but not to a window niri hasn't listed", at(null, null),
            JSON.stringify(Sessions.reopening));
        root.lists61();
        Sessions.windowHeard(Niri.windows[61]);
        Sessions.settleTimer.stop();
        Expect.expect("until it's listed as none of the walk's own", at(61, 61),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false }];
        Niri.current = 60;
        root.lists60();
        Sessions.windowHeard(Object.assign({ session: true }, Niri.windows[60]));
        Sessions.settleTimer.stop();
        Expect.expect("nor to a late one of its own, heard before it's listed", at(61, 61),
            JSON.stringify(Sessions.reopening));
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        Niri.current = 95;
        Expect.expect("nor anywhere behind the lock", at(61, 61),
            JSON.stringify(Sessions.reopening));
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        Niri.current = 90;
        const old = [cases.backs(90), cases.backs(50)];
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("a wait then gives the keys back to where he went",
            cases.backs(90) === old[0] + 1 && cases.backs(50) === old[1],
            JSON.stringify(Niri.acts.slice(-3)));
        // Its landing keeps the window the last walk left the keys in its
        // own, and the wait ending with the keys still there, its window
        // opened or not, leaves where he was. Paced, so the walk goes on
        // no further here.
        Niri.current = 90;
        Sessions.reopening.waiting = landing();
        Niri.current = 61;
        Sessions.leftOwn = [61];
        Niri.current = 96;
        Niri.current = 95;
        Expect.expect("where its focus lands keeps the window the last left the keys in",
            at(61, 61) && JSON.stringify(Sessions.leftOwn) === "[61]",
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        Sessions.reopening.queue = [{ one: { id: "s-71" } }];
        Sessions.reopenStartedAt = Date.now();
        cases.listsAt(70, 6, [5, 1]);
        Sessions.reopening.waiting.opened = 70;
        Sessions.placeOpened();
        Sessions.settleTimer.stop();
        Expect.expect("and as the wait ends with nobody moving, it's still where he was",
            at(61, 61) && JSON.stringify(Sessions.leftOwn) === "[61]",
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        Sessions.reopening.waiting = landing();
        Sessions.waitedOnNoMore("pi-session.70", "its case let it go");
        Expect.expect("as when it's let go with no window come",
            Sessions.reopening.waiting === null && at(61, 61)
                && JSON.stringify(Sessions.leftOwn) === "[61]",
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        Niri.current = 96;
        Expect.expect("and his move there after, the wait over, is his",
            at(96, 96) && Sessions.leftOwn.length === 0,
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        // The last walk's end focusing his window where this one's place
        // lands, asked before it, leaves niri nothing to tell for it.
        Niri.current = 91;
        front(10);
        Sessions.leftWhenFocused = { to: 95, own: [] };
        Sessions.focusingAlone = [93, 95];
        Sessions.reopening.focusing = [91, 93];
        const listed = Niri.windows;
        Niri.windows = Object.assign({}, listed, { "93": { id: 93, pid: 930,
            "workspace_id": 14, opened: "kitty", layout: { "pos_in_scrolling_layout": [3, 1] } } });
        const asked = Sessions.landsOnFor(2, Sessions.reopening);
        Expect.expect("every focus asked and not yet carried out is kept in the order asked",
            JSON.stringify(asked.before) === "[93,95,91,93]", JSON.stringify(asked));
        Sessions.leftWhenFocused = { to: 96, own: [] };
        const ending = Sessions.landsOnFor(2, Sessions.reopening);
        Expect.expect("the last walk's end's among them where neither list holds it",
            JSON.stringify(ending.before) === "[93,95,91,93,96]", JSON.stringify(ending));
        // One niri no longer lists, and one at the head for the window the
        // keys are in, are asks niri tells nothing for, so none is waited on.
        Niri.windows = listed;
        Sessions.focusingAlone = [93, 91, 95];
        Expect.expect("those niri tells nothing for are left out of what it waits on",
            JSON.stringify(Sessions.landsOnFor(2, Sessions.reopening).before) === "[95,91,96]",
            JSON.stringify(Sessions.landsOnFor(2, Sessions.reopening)));
        // An empty workspace's focus, asked as null (comeHome), is carried
        // out by niri taking the keys nowhere, so it's waited on.
        const focusing = Sessions.reopening.focusing;
        Sessions.focusingAlone = [null, 91];
        Sessions.reopening.focusing = [];
        Expect.expect("an empty workspace's focus is waited on, and the window after it",
            JSON.stringify(Sessions.landsOnFor(2, Sessions.reopening).before) === "[null,91,96]",
            JSON.stringify(Sessions.landsOnFor(2, Sessions.reopening)));
        Sessions.reopening.focusing = focusing;
        Sessions.leftWhenFocused = { to: 95, own: [] };
        Sessions.reopening.focusing = [];
        Sessions.focusingAlone = [95];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        Niri.current = 95;
        Niri.current = 96;
        Expect.expect("so the last walk's end landing there ends it", at(96, 96),
            JSON.stringify(Sessions.reopening));
        // The last walk's end carried out after both lists let it go is
        // where he went, as it was before landings.
        Sessions.reopening.waiting = null;
        Sessions.leftWhenFocused = { to: 91, own: [] };
        Niri.current = 91;
        Expect.expect("and its end carried out with no list holding it is followed",
            at(91, 91), JSON.stringify(Sessions.reopening));
        // And with a landing open, the end carried out elsewhere opens it
        // again, so niri telling it after is the walk's.
        front(14);
        Niri.current = 95;
        Sessions.leftWhenFocused = { to: 91, own: [] };
        Sessions.reopening.focusing = [];
        Sessions.focusingAlone = [];
        Sessions.reopening.waiting = Object.assign(landing(), {
            landsOn: Sessions.landsOnFor(2, Sessions.reopening) });
        front(10);
        Niri.current = 91;
        Expect.expect("an end carried out with a landing open, elsewhere, opens it again",
            at(91, 91) && !told(), JSON.stringify(Sessions.reopening));
        front(14);
        Niri.current = 95;
        Expect.expect("so niri telling it after is the walk's", at(91, 91) && told(),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening = null;
        Sessions.reopenStartedAt = 0;
        Sessions.reopenSoon();
    }

    // A walk begun with no window of Joel's focused, or one kept for a late
    // window that settles it again after he's moved on, begins again where
    // he is as it settles, so a wait gives back there; with the focus on a
    // window of its own then, it keeps where it began, even nowhere.
    function beganNowhere() {
        const cases = root.cases;
        for (const [began, at, back] of [[null, 8, 8], [90, 8, 8], [90, 7, 90], [null, 7, null]]) {
            cases.laptopHolds([7, 8]);
            cases.reopened([cases.keptAt(7, 1)]);
            Sessions.reopening.began = began;
            Sessions.reopening.settling = false;
            Niri.current = at;
            Sessions.settleReopened();
            Sessions.settleTimer.stop();
            const old = [cases.backs(8), cases.backs(90)];
            cases.rounds(1);
            Niri.current = 95;
            Niri.current = 7;
            cases.rounds(2);
            const backs = [cases.backs(8) - old[0], cases.backs(90) - old[1]];
            const given = back === null ? [0, 0] : [Number(back === 8), Number(back === 90)];
            Expect.expect(`begun in ${began}, settled in ${at}, a wait gives back to ${back}`,
                Sessions.reopening.back === back && Sessions.reopening.began === back
                    && backs[0] === given[0] && backs[1] === given[1],
                `${backs} ${JSON.stringify(Sessions.reopening)}`);
        }
    }

    // A walk notes the window Joel is in as it begins, and again as
    // sessions join it, so a wait gives back to where he is now; but never
    // one of its own, where its sessions left the focus: placed, behind the
    // lock, focused last or come late by its app id, unheard yet. Then it
    // keeps where he was as it last settled, else where it began, even
    // nowhere.
    function beginsWhereHeIs() {
        const cases = root.cases;
        cases.laptopHolds([7, 95, 50]);
        Sessions.reopening = null;
        Niri.current = 90;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("a walk notes the window Joel began in",
            Sessions.reopening?.began === 90 && Sessions.reopening?.back === 90,
            JSON.stringify(Sessions.reopening));
        root.keptDone();
        // Screens still being looked at, so a joining opens nothing yet,
        // and the walk doesn't settle again between the two.
        Sessions.reopening.looking = [];
        Niri.current = 95;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("and one kept notes it again as sessions join it",
            Sessions.reopening?.began === 95 && Sessions.reopening?.back === 95,
            JSON.stringify(Sessions.reopening));
        // What that's for: a move it waits for next gives the focus back
        // there, not to where it first began.
        const old = [cases.backs(95), cases.backs(90)];
        Sessions.reopening.placed = [cases.keptAt(7, 1)];
        Sessions.reopening.settling = true;
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("so a wait after the join gives the focus back to where he joined from",
            cases.backs(95) === old[0] + 1 && cases.backs(90) === old[1],
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.placed = [];
        Sessions.reopening.settling = false;
        Niri.current = 50;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("and at each joining, he having gone to a window none of its own",
            Sessions.reopening?.began === 50 && Sessions.reopening?.back === 50,
            JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.reopening.back = null;
        Sessions.reopening.began = null;
        Sessions.reopening.focusedBy = [50];
        Niri.current = 50;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("one running, begun nowhere, isn't begun in a session it opened",
            Sessions.reopening !== null && Sessions.reopening.began === null,
            JSON.stringify(Sessions.reopening));
        root.keptDone();
        Niri.current = 95;
        Sessions.reopening.placed = [cases.keptAt(7, 1)];
        Sessions.settleReopened();
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Niri.current = 7;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("nor one it placed, but where he was as it settled again",
            Sessions.reopening.began === 95 && Sessions.reopening.back === 95,
            JSON.stringify(Sessions.reopening));
        root.joinsOn(7, [{ entry: cases.keptAt(7, 1), waiting: null }]);
        Expect.expect("nor one behind the lock, but where he began",
            Sessions.reopening.began === 90 && Sessions.reopening.back === 90,
            JSON.stringify(Sessions.reopening));
        Niri.windows = Object.assign({}, Niri.windows, { "60": { id: 60, pid: 600,
            workspace_id: 6, opened: "pi-session.60",
            layout: { pos_in_scrolling_layout: [5, 1] } } });
        root.joinsOn(60, []);
        Expect.expect("nor its late one, unheard yet, by its app id",
            Sessions.reopening.began === 90 && Sessions.reopening.back === 90,
            JSON.stringify(Sessions.reopening));
        root.beginsAfterLate();
    }
    // A walk kept for its late window, joined with the focus on window
    // `id` and `behind` held behind the lock.
    function joinsOn(id, behind) {
        root.keptDone();
        Sessions.reopening.looking = [];
        Sessions.reopening.behind = behind;
        Niri.current = id;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
    }
    // The late window takes the keys as it comes, and with it the walk is
    // let go: one begun while the focus stays there gives none back, and
    // one begun after Joel has been elsewhere begins where he is.
    function beginsAfterLate() {
        root.keptDone();
        Niri.current = 60;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        root.cases.rounds(1);
        Expect.expect("its late window come, the walk is let go",
            Sessions.reopening === null && Sessions.leftOwn.includes(60),
            JSON.stringify(Sessions.leftOwn));
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("one begun in the late window gives the focus back to none, settled too",
            Sessions.reopening?.began === null && Sessions.reopening?.back === null
                && Sessions.reopening?.leftIn === 60 && Sessions.leftOwn.includes(60),
            JSON.stringify(Sessions.reopening));
        Sessions.reopening.placed = [root.cases.keptAt(7, 1)];
        Sessions.reopening.settling = true;
        const old = root.cases.backs(60);
        root.cases.rounds(1);
        Niri.current = 7;
        root.cases.rounds(2);
        Expect.expect("so a wait gives nothing back to it", root.cases.backs(60) === old,
            JSON.stringify(Sessions.reopening));
        root.cases.monitorHolds7();
        root.cases.rounds(1);
        Expect.expect("but its end puts the keys back there, as the one before left them",
            Sessions.reopening === null && root.cases.backs(60) === old + 1,
            JSON.stringify(Niri.acts.slice(-2)));
        Sessions.leftOwn = [60];
        Niri.current = 60;
        root.joins();
        Niri.current = 95;
        Expect.expect("and gone to his own window, it follows him there",
            Sessions.reopening?.began === 95 && Sessions.reopening?.back === 95
                && Sessions.reopening?.leftIn === null, JSON.stringify(Sessions.reopening));
        Sessions.reopening = null;
        Sessions.leftOwn = [60];
        Niri.current = 90;
        Niri.current = 60;
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("one begun there after he's been in his own window begins there",
            Sessions.reopening?.began === 60, JSON.stringify(Sessions.reopening));
    }
    // Session 60's window as niri lists it, come late on the laptop.
    function lists60() {
        Niri.windows = Object.assign({}, Niri.windows, { "60": { id: 60, pid: 600,
            workspace_id: 6, opened: "pi-session.60",
            layout: { pos_in_scrolling_layout: [5, 1] } } });
    }
    function joins() {
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
    }
    // A walk owns only what holds the keys it left: a session Joel asked
    // for is his, behind the lock too; one that opened behind the lock, or
    // beside him, is its own; a walk kept idle owns none it placed, where
    // he goes meanwhile, an empty workspace too but not a window niri
    // hasn't listed, staying his as it's joined or settled; one let go owns
    // only the window it left the keys in, while they stay there; and a
    // window closed meanwhile is never focused.
    function onlyItsOwn() {
        const cases = root.cases;
        cases.laptopHolds([7, 50, 95]);
        cases.reopened([]);
        root.opens50({ focuses: true, asked: true });
        Niri.current = 50;
        root.joins();
        Expect.expect("a session he asked for, gone into, is where he is",
            Sessions.reopening.began === 50, JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        root.opens50({});
        Sessions.behindTheLock = false;
        Sessions.lockGone();
        Sessions.settleTimer.stop();
        Niri.current = 50;
        root.joins();
        Expect.expect("one opened behind the lock with no place is the walk's own",
            Sessions.reopening.began === 90, JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.behindTheLock = true;
        Sessions.lockLetGo = false;
        root.opens50({ focuses: true, asked: true });
        Sessions.behindTheLock = false;
        Sessions.lockGone();
        Sessions.settleTimer.stop();
        Niri.current = 50;
        root.joins();
        Expect.expect("one he asked for behind the lock, gone into, is where he is",
            Sessions.reopening.began === 50, JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        root.opens50({});
        Niri.current = 50;
        root.joins();
        Expect.expect("one opened beside him, gone into, is the walk's own",
            Sessions.reopening.began === 90, JSON.stringify(Sessions.reopening));
        root.keptDone();
        Sessions.reopening.placed = [cases.keptAt(7, 1)];
        Niri.current = 7;
        root.joins();
        Expect.expect("one a kept walk placed, gone into, is where he is",
            Sessions.reopening.began === 7, JSON.stringify(Sessions.reopening));
        root.joins();
        Expect.expect("and stays where he is as it's joined again",
            Sessions.reopening.began === 7 && Sessions.reopening.back === 7,
            JSON.stringify(Sessions.reopening));
        root.keptDone();
        Sessions.reopening.placed = [cases.keptAt(7, 1)];
        Niri.current = 7;
        root.lists60();
        Niri.current = 60;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        Expect.expect("and where it gives back to once its late window comes",
            Sessions.reopening?.back === 7, JSON.stringify(Sessions.reopening));
        Sessions.reopening.placed.forEach(one => {
            one.landed = true;
        });
        Sessions.reopening.focused = true;
        cases.rounds(1);
        Expect.expect("so let go after focusing a place, it gives the keys back there",
            Niri.acts[Niri.acts.length - 1]?.FocusWindow?.id === 7,
            JSON.stringify(Niri.acts[Niri.acts.length - 1]));
        Expect.expect("with the keys in its window till niri carries that out, it's its own",
            Sessions.reopening === null && JSON.stringify(Sessions.leftOwn) === "[60]",
            JSON.stringify(Sessions.leftOwn));
        Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
        Sessions.settleTimer.stop();
        Expect.expect("so a walk begun meanwhile doesn't take it for his",
            Sessions.reopening?.began === null && Sessions.reopening?.leftIn === 60,
            JSON.stringify(Sessions.reopening));
        Niri.current = 7;
        Expect.expect("and once niri does, it owns none of his, and that walk is where he is",
            Sessions.leftOwn.length === 0 && Sessions.reopening?.began === 7
                && Sessions.reopening?.back === 7 && Sessions.reopening?.leftIn === null,
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        // One begun where the last left the keys, its end putting them back
        // there from its session, leaves them in the last walk's own again.
        const endsInLeft = () => {
            Sessions.reopening = null;
            Sessions.leftOwn = [60];
            Niri.current = 60;
            Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
            Sessions.settleTimer.stop();
            Sessions.reopening.placed = [Object.assign(cases.keptAt(7, 1), { landed: true })];
            Sessions.reopening.focused = true;
            Sessions.reopening.focusing = [7];
            Niri.current = 7;
            cases.rounds(1);
            Sessions.reopenHere([], () => {}, () => null, "", () => [], false, null);
            Sessions.settleTimer.stop();
            return Niri.acts[Niri.acts.length - 1]?.FocusWindow?.id === 60
                && Sessions.reopening?.leftIn === 7;
        };
        const ended = endsInLeft();
        Niri.current = 60;
        Expect.expect("and a walk begun before niri carries that out begins there",
            ended && Sessions.reopening?.leftIn === 60
                && JSON.stringify(Sessions.leftOwn) === "[60]",
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        const again = endsInLeft();
        Niri.current = 90;
        Niri.current = 60;
        Expect.expect("but once Joel moves first, niri carrying it out after leaves none its own",
            again && Sessions.leftOwn.length === 0 && Sessions.reopening?.began === 90
                && Sessions.reopening?.back === 90 && Sessions.reopening?.leftIn === null,
            JSON.stringify(Sessions.leftOwn) + JSON.stringify(Sessions.reopening));
        // One kept for a late window, its end giving the keys back, keeps
        // what it asks after that its own as niri carries both out.
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true })]);
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false }];
        Sessions.reopening.focused = true;
        Sessions.reopening.back = 90;
        Niri.current = 7;
        cases.rounds(1);
        const keptGave = Niri.acts[Niri.acts.length - 1]?.FocusWindow?.id === 90
            && Sessions.reopening?.idle === true;
        Sessions.focusForWalk([7]);
        Niri.current = 90;
        Niri.current = 7;
        Expect.expect("one kept idle keeps its asks after its end's focus its own",
            keptGave && Sessions.reopening?.began === 90, JSON.stringify(Sessions.reopening));
        root.keptDone();
        Niri.current = 61;
        Expect.expect("a window niri hasn't listed yet isn't taken as where he went",
            Sessions.reopening.began === 90, JSON.stringify(Sessions.reopening));
        root.lists61();
        Sessions.windowHeard(Niri.windows[61]);
        Expect.expect("until niri lists it as none of the walk's own",
            Sessions.reopening.began === 61, JSON.stringify(Sessions.reopening));
        Niri.current = null;
        root.lists60();
        Expect.expect("an empty workspace he goes to while it's kept is his",
            Sessions.reopening.began === null, JSON.stringify(Sessions.reopening));
        Niri.current = 60;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        Expect.expect("so its late window come, it gives back to none",
            Sessions.reopening?.back === null, JSON.stringify(Sessions.reopening));
        for (const wakes of ["settling", "joining"]) {
            root.keptDone();
            Sessions.reopening.placed = [cases.keptAt(7, 1)];
            Sessions.reopening.looking = [];
            if (wakes === "settling")
                Sessions.settleReopened();
            else
                root.joins();
            Sessions.settleTimer.stop();
            Niri.current = 7;
            root.joins();
            Expect.expect(`but its own again once ${wakes}`,
                Sessions.reopening.began === 90, JSON.stringify(Sessions.reopening));
        }
        cases.reopened([]);
        root.opens50({});
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false }];
        cases.rounds(1);
        Niri.current = 50;
        root.joins();
        Expect.expect("one it opened before it was kept, gone into, is where he is",
            Sessions.reopening.began === 50, JSON.stringify(Sessions.reopening));
        root.keptDone();
        Niri.current = 95;
        root.lists60();
        Niri.current = 60;
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        Expect.expect("its late window come, where he went while kept is where it gives back",
            Sessions.reopening?.back === 95, JSON.stringify(Sessions.reopening));
        root.keptDone();
        root.lists60();
        Sessions.reopenedWindow(60);
        Sessions.settleTimer.stop();
        cases.rounds(1);
        Expect.expect("its late window come, it's let go, keeping none of his as its own",
            Sessions.reopening === null && Sessions.leftOwn.length === 0,
            JSON.stringify(Sessions.leftOwn));
        Niri.current = 60;
        root.joins();
        Expect.expect("one let go while he's in his window owns none he goes to after",
            Sessions.reopening?.began === 60, JSON.stringify(Sessions.leftOwn));
        cases.laptopHolds([7, 50]);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true })]);
        root.opens50({});
        Niri.current = 7;
        cases.rounds(1);
        Expect.expect("let go with the keys in one of its windows, it owns only that one",
            Sessions.reopening === null && Sessions.leftOwn.length === 1
                && Sessions.leftOwn[0] === 7, JSON.stringify(Sessions.leftOwn));
        Niri.current = 50;
        root.joins();
        Expect.expect("so another of its sessions he goes to is where he is",
            Sessions.reopening?.began === 50, JSON.stringify(Sessions.reopening));
        cases.reopened([]);
        Sessions.reopening.back = 96;
        Sessions.reopening.focused = true;
        cases.rounds(1);
        Expect.expect("a window closed meanwhile is never focused",
            Niri.acts.every(act => act.FocusWindow?.id !== 96), JSON.stringify(Niri.acts));
    }
    // A walk begun in Joel's window run to its end with one session's
    // window yet to come, so it's kept for it, and focuses none at its end.
    function keptDone() {
        root.cases.reopened([]);
        Sessions.reopening.back = 90;
        Sessions.reopening.late = [{ classed: "pi-session.60", opened: null, id: "s-60",
            at: null, away: null, quiet: false }];
        root.cases.rounds(1);
        Expect.expect("a walk run to its end with a window still to come is kept",
            Sessions.reopening !== null && !Sessions.reopening.settling
                && Sessions.reopening.back === null,
            JSON.stringify(Sessions.reopening));
    }

    // Each focus the walk gives takes it from the one before: going into
    // a window the walk focused earlier, or into the last after his own,
    // is Joel's doing, and nothing is given back.
    function earlierIsHis() {
        const cases = root.cases;
        cases.laptopHolds([7, 8, 50, 51]);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { quiet: true })]);
        Sessions.focusedForWalk([50]);
        Sessions.focusedForWalk([51]);
        Sessions.reopening.back = 90;
        Niri.current = 50;
        const old = cases.backs(90);
        cases.rounds(3);
        Expect.expect("one the walk focused before its last stays his",
            cases.backs(90) === old, JSON.stringify(Sessions.reopening));
        Niri.current = 90;
        Niri.current = 51;
        cases.rounds(2);
        Expect.expect("and the last, once he's been back in his own",
            cases.backs(90) === old, JSON.stringify(Sessions.reopening));
    }

    // The focus a move niri carried out at once took is given back while a
    // later window, moved quietly, is waited for.
    function earlierFocus() {
        const cases = root.cases;
        cases.laptopHolds([7, 8]);
        const first = cases.keptAt(7, 1);
        const second = Object.assign(cases.keptAt(8, 2), { quiet: true });
        cases.reopened([first, second]);
        Sessions.reopening.back = 90;
        const old = cases.backs(90);
        const said = () => `${cases.backs(90) - old} backs, ${JSON.stringify(first)} `
            + JSON.stringify(second);
        cases.rounds(1);
        cases.monitorHolds7();
        Niri.current = 7;
        cases.rounds(3);
        Expect.expect("while the next is waited for, the focus the first's move took is given back",
            first.landed === true && second.tries === 1 && second.moved !== undefined
                && cases.backs(90) === old + 1, said());
    }

    // One sent to join a session already on the monitor focuses that
    // session first: with niri leaving the focus there and the move not
    // carried out, it's given back from the neighbour.
    function fromNeighbour() {
        const cases = root.cases;
        cases.laptopHolds([7, 8]);
        cases.monitorHolds7();
        const joining = cases.keptAt(8, 2);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), joining]);
        Sessions.reopening.back = 90;
        const old = cases.backs(90);
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("the focus a join left on its neighbour is given back",
            joining.tries === 1 && joining.moved !== undefined && cases.backs(90) === old + 1,
            `${JSON.stringify(joining)} ${cases.backs(90) - old}`);
        // Given back from the joining one, the keys left the neighbour too:
        // niri puts him back, and going into the neighbour while a later
        // one is waited for is his doing.
        cases.laptopHolds([7, 8, 9]);
        cases.monitorHolds7();
        const second = cases.keptAt(8, 2);
        const third = Object.assign(cases.keptAt(9, 3), { quiet: true });
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), second, third]);
        Sessions.reopening.back = 90;
        const before = cases.backs(90);
        cases.rounds(1);
        Niri.current = 8;
        cases.rounds(2);
        Niri.current = 90;
        cases.listsAt(8, 14, [2, 1]);
        cases.rounds(2);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("given back from the joining one, the neighbour is his to go into",
            third.moved !== undefined && cases.backs(90) === before + 1,
            `${cases.backs(90) - before} ${JSON.stringify(third)} `
                + JSON.stringify(Sessions.reopening));
        // Given back from the neighbour, niri carries out the move's focus
        // and then the give-back: every focus asked before it is spent, so
        // going into the joined one while a later one is waited for is his.
        cases.laptopHolds([7, 8, 9]);
        cases.monitorHolds7();
        const joined = cases.keptAt(8, 2);
        const quiet = Object.assign(cases.keptAt(9, 3), { quiet: true });
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), joined, quiet]);
        Sessions.reopening.back = 90;
        const first = cases.backs(90);
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Niri.current = 8;
        Niri.current = 90;
        cases.listsAt(8, 14, [2, 1]);
        cases.rounds(2);
        Niri.current = 8;
        cases.rounds(2);
        Expect.expect("given back from the neighbour, the joined one is his once he's back",
            quiet.moved !== undefined && cases.backs(90) === first + 1,
            `${cases.backs(90) - first} ${JSON.stringify(quiet)} `
                + JSON.stringify(Sessions.reopening));
    }

    // The same join begun in that neighbour, the window Joel was in: niri
    // focusing it as the walk asked, then the joining one as its move
    // does, is none of his doing, so the keys go back to the neighbour.
    function neighbourBegan() {
        const cases = root.cases;
        cases.laptopHolds([7, 8]);
        cases.monitorHolds7();
        const joining = cases.keptAt(8, 2);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), joining]);
        Sessions.reopening.back = 7;
        Sessions.reopening.began = 7;
        cases.rounds(1);
        const old = cases.backs(7);
        Niri.current = 7;
        cases.rounds(1);
        Expect.expect("with niri still on where he began, nothing is given back to it from it",
            cases.backs(7) === old, JSON.stringify(Sessions.reopening));
        Niri.current = 8;
        cases.rounds(2);
        Expect.expect("niri carrying out the walk's focus on where he began takes nothing back",
            joining.moved !== undefined && cases.backs(7) === old + 1,
            `${JSON.stringify(joining)} ${JSON.stringify(Sessions.reopening)}`);
        // Niri already on that neighbour as the walk focuses it tells
        // nothing of it, so the walk mustn't give back to it from itself.
        cases.laptopHolds([7, 8]);
        cases.monitorHolds7();
        const again = cases.keptAt(8, 2);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), again]);
        Sessions.reopening.back = 7;
        Sessions.reopening.began = 7;
        Niri.current = 7;
        const still = cases.backs(7);
        cases.rounds(2);
        Expect.expect("with niri on it as it's focused, nothing is given back to it from it",
            cases.backs(7) === still + 1, `${cases.backs(7) - still}`);
    }

    // One on the right workspace in the wrong column is focused to move it
    // there: with niri leaving the focus on it and the column as it was,
    // it's given back.
    function columnMove() {
        const cases = root.cases;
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
        cases.monitorHolds7();
        const shifted = cases.keptAt(8, 2);
        cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true }), shifted]);
        Sessions.reopening.back = 90;
        const old = cases.backs(90);
        cases.rounds(1);
        Niri.current = 8;
        cases.rounds(2);
        Expect.expect("the focus a column move took is given back while it's waited for",
            shifted.tries === 1 && shifted.moved !== undefined && cases.backs(90) === old + 1,
            `${JSON.stringify(shifted)} ${cases.backs(90) - old}`);
    }

    // Gone since, it's forgotten: settling again or joined, the walk takes
    // where he is, never the closed one.
    function closedForgotten() {
        const cases = root.cases;
        for (const wakes of ["settling", "joining"]) {
            cases.laptopHolds([7, 8]);
            cases.reopened([cases.keptAt(7, 1)]);
            Sessions.reopening.back = 90;
            const left = Object.assign({}, Niri.windows);
            delete left["90"];
            Niri.windows = left;
            Sessions.reopening.looking = [];
            Niri.current = wakes === "settling" ? 8 : 7;
            if (wakes === "settling")
                Sessions.settleReopened();
            else
                root.joins();
            Sessions.settleTimer.stop();
            const now = wakes === "settling" ? 8 : null;
            Expect.expect(`a closed window he began in is forgotten ${wakes}`,
                Sessions.reopening.back === now && Sessions.reopening.began === now,
                JSON.stringify(Sessions.reopening));
        }
    }

    // The window Joel began in, closed while a move is waited for, is
    // given nothing: niri would be asked to focus a window that's gone.
    function closedBegan() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        const stuck = cases.keptAt(7, 1);
        cases.reopened([stuck]);
        Sessions.reopening.back = 90;
        const left = Object.assign({}, Niri.windows);
        delete left["90"];
        Niri.windows = left;
        const old = cases.backs(90);
        cases.rounds(1);
        Niri.current = 7;
        cases.rounds(2);
        Expect.expect("a window he began in that's closed is given no focus back",
            stuck.moved !== undefined && cases.backs(90) === old,
            JSON.stringify(Sessions.reopening));
    }

    // A twin put back while the walk is kept for its late window is moved
    // with the focus, but the walk notes none of it as its own focus, so
    // the late window's settling never gives back from a window he opened.
    function twinPutBack() {
        const cases = root.cases;
        cases.laptopHolds([7]);
        root.keptDone();
        const twin = { id: 92, pid: 920, app_id: "chat", title: "chat", workspace_id: 6,
            layout: { pos_in_scrolling_layout: [3, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "92": twin });
        Sessions.puttingBack = { boot: "b0", used: [], back: [], seen: [], given: [],
            kept: [{ app: "chat", title: "chat", screen: "Gull Wide 2", output: "Virtual-2",
                workspace: 1, column: 1, tile: 1 }] };
        const asked = cases.askedOf(92);
        Sessions.putBack(twin);
        Sessions.puttingBack = null;
        Expect.expect("a twin put back is moved, and isn't noted as the walk's focus",
            cases.askedOf(92) > asked && !(Sessions.reopening?.focusedBy ?? []).includes(92),
            `${JSON.stringify(Niri.acts.slice(-3))} ${JSON.stringify(Sessions.reopening)}`);
        Niri.current = 92;
        Expect.expect("so the window as he opened it is where he is",
            Sessions.reopening?.began === 92, JSON.stringify(Sessions.reopening));
    }

    // niri carrying out what was asked of it since act `from`: each focus,
    // and each move that takes it.
    function carryOut(from) {
        for (const act of Niri.acts.slice(from)) {
            if (act.FocusWindow !== undefined)
                Niri.current = act.FocusWindow.id;
            else if (act.MoveWindowToWorkspace?.focus === true)
                Niri.current = act.MoveWindowToWorkspace.window_id;
        }
    }

    // The shell's own round trips as a walk is let go, putting a twin back
    // and then focusing the window the keys were in, at its end or as the
    // screens are arranged after, leave the window it left them in its own;
    // only Joel moving them lets it go.
    function roundTrips() {
        const cases = root.cases;
        for (const by of ["at its end", "after it"]) {
            cases.laptopHolds([7, 50]);
            cases.reopened([Object.assign(cases.keptAt(7, 1), { landed: true })]);
            root.opens50({});
            // Begun nowhere, as after a boot, so its end focuses nothing.
            Sessions.reopening.back = null;
            Sessions.reopening.began = null;
            Niri.current = 7;
            const twin = { id: 92, pid: 920, app_id: "chat", title: "chat", workspace_id: 6,
                layout: { pos_in_scrolling_layout: [4, 1] } };
            Niri.windows = Object.assign({}, Niri.windows, { "92": twin });
            const putting = () => {
                Sessions.puttingBack = { boot: "b0", used: [], back: [], seen: [], given: [],
                    kept: [{ app: "chat", title: "chat", screen: "Gull Wide 2",
                        output: "Virtual-2", workspace: 1, column: 1, tile: 1 }] };
            };
            if (by === "at its end")
                putting();
            const acts = Niri.acts.length;
            const before = cases.askedOf(92);
            cases.rounds(1);
            if (by === "after it") {
                putting();
                Sessions.putBackOpen();
            }
            Sessions.puttingBack = null;
            const moved = cases.askedOf(92) > before;
            root.carryOut(acts);
            Expect.expect(`a twin put back ${by} leaves the window it left the keys in its own`,
                moved && Sessions.reopening === null && Niri.current === 7
                    && Sessions.leftOwn.length === 1 && Sessions.leftOwn[0] === 7,
                `${JSON.stringify(Sessions.leftOwn)} ${JSON.stringify(Niri.acts.slice(acts))}`);
            Niri.current = 90;
            Expect.expect(`until he leaves it, ${by}`, Sessions.leftOwn.length === 0,
                JSON.stringify(Sessions.leftOwn));
        }
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }
}
