pragma ComponentBehavior: Bound
// Presses a start and his words to a new session where each is begun
// with no window and shown in an ostiole once its pi says it runs
// (modules/quickshell/Sessions.qml's begunHeld, startsLooked and
// rowsUnshown), with niri, the machine's node and the one address stood
// in (tests/stand-ins). Nothing shows of one begun so, so each end of
// the press is told the launcher's foot by the name the press gives it,
// heard here as the shell tells it: that it was begun; that it isn't
// shown yet, once, where its pi hasn't said it runs in the time a start
// is given, by the shell's own clock, the session still due; that it
// runs after all, as it is
// shown then; and that it never was, as it is let go, late or with
// nothing begun for it. The same start pressed while the first is due
// begins nothing, said, and may be pressed again once the first is due
// no more; words are said by how they begin. Where the machine's pi is
// found not to run, or the folder is gone, a window of its own opens as
// it did and nothing is held for it. It exits 0 once that holds, and
// otherwise 1, saying what didn't. The check reads what the shell wrote
// for the lines of each end.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

ShellRoot {
    id: root

    // A folder that is there, for each session started to begin in.
    readonly property string folder: `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`
    // His words to a new session, longer than the foot says them.
    readonly property string words: "carry this on, and on past what the foot says"
    readonly property string wordsSaid: "carry this on, and on pa"
    // Longer ago than a session begun is taken as begun (Reopening.js).
    readonly property int longAgo: 6 * 60 * 1000
    // How often the shell looks for one due that never came to run, in
    // the step that waits for that, and the shell's own, put back after.
    readonly property int shortSweep: 200
    property int fullSweep: 0
    // How far short of a start's time a press is laid for the shell's
    // clock to end it, and how far past it for a look after.
    readonly property int short: 300

    // What the launcher's foot was told, each as its name and its why.
    property var footed: []
    // Each ask the node was put.
    property var nodeAsked: []
    // The ids the shell minted, in the order each came due an ostiole.
    property var minted: []
    Connections {
        target: Sessions
        function onUnhosted(session, why) {
            root.footed = root.footed.concat([`${session.name || session.address}: ${why}`]);
        }
        function onRowsDueChanged() {
            const fresh = Object.keys(Sessions.rowsDue).filter(id => !root.minted.includes(id));
            root.minted = root.minted.concat(fresh);
        }
    }

    // How much of each had been said as the step began.
    property var from: ({ foot: 0, spawns: 0, acts: 0, asked: 0 })
    property double began: 0
    // What came of the step: the foot's lines, the windows of their own
    // opened, the windows raised, the starts the node was asked, and how
    // many sessions are due an ostiole.
    function seen() {
        return { foot: footed.slice(from.foot),
            windows: Niri.spawns.slice(from.spawns)
                .filter(spawned => spawned.includes("pi-session")).length,
            raised: Niri.acts.slice(from.acts).filter(act => act.FocusWindow)
                .map(act => act.FocusWindow.id),
            started: nodeAsked.slice(from.asked).filter(put => put.includes(" start ")).length,
            due: Object.keys(Sessions.rowsDue).length };
    }
    // What a step means to have come of it, of `foot` and the rest named.
    function meant(foot, rest) {
        return Object.assign({ foot, windows: 0, raised: [], started: 0, due: 0 }, rest);
    }
    // Lays the press of the one due as `id` as made `ago` before now.
    function aged(id, ago) {
        const older = Object.assign({}, Sessions.rowsDue[id], { at: Date.now() - ago });
        Sessions.rowsDue = Object.assign(Object.create(null), Sessions.rowsDue, { [id]: older });
    }
    // The node tells of `id` running at `address`, stamped past its last.
    property int tellings: 0
    function runs(id, address) {
        tellings += 1;
        const stamp = { told: String(tellings).padStart(16, "0") };
        node.tell({ changed: [Object.assign(GoToCases.held(Sessions.machine, id, address),
            stamp)] });
    }
    function keel() {
        Sessions.start("QEST-KEEL", root.folder, false, "Keel");
    }
    function adrift() {
        Sessions.start("QEST-ADRIFT", `${root.folder}-given-back`, false, "Adrift");
    }

    // Each press in turn: `does` presses it or lays what ends it, `meant`
    // is what came of it, and `after` puts back what it set.
    readonly property var steps: [
        { path: "a start begun with no window says so at the foot", does: root.keel,
            meant: root.meant(["Keel: heldBegun"], { started: 1, due: 1 }) },
        // With no window to say the first took, a second Return began a
        // second session beside it.
        { path: "the same start pressed while the first is due begins nothing, said",
            does: root.keel, meant: root.meant(["Keel: heldAlready"], { due: 1 }) },
        { path: "a start on another quest is begun beside it",
            does: () => Sessions.start("QEST-LEAD", root.folder, true, "Lead"),
            meant: root.meant(["Lead: heldBegun"], { started: 1, due: 2 }) },
        // Laid as pressed a moment short of a start's time, so the line
        // comes of the shell's own clock, which looks as that time ends.
        { path: "one whose pi hasn't said it runs in a start's time is said not shown yet",
            does: () => root.aged(root.minted[0], Sessions.startsWithin - root.short),
            meant: root.meant(["Keel: heldUnseen"], { due: 2 }) },
        { path: "looked at again past that time, it is not said twice",
            does: () => root.aged(root.minted[0], Sessions.startsWithin + root.short),
            meant: root.meant([], { due: 2 }) },
        { path: "it comes to run after all: said so, and shown in an ostiole",
            does: () => root.runs(root.minted[0], "STARTED"),
            meant: root.meant(["Keel: heldCame"], { raised: [51], due: 1 }) },
        { path: "the same start pressed once the first is shown begins another",
            does: root.keel, meant: root.meant(["Keel: heldBegun"], { started: 1, due: 2 }) },
        // Long past a start's time too, so it is said not shown yet first.
        { path: "one whose pi never says it runs is said not shown as it is let go",
            does: () => {
                root.fullSweep = Sessions.rowsSwept;
                Sessions.rowsSwept = root.shortSweep;
                root.aged(root.minted[1], root.longAgo);
            },
            meant: root.meant(["Lead: heldUnseen", "Lead: heldLost"], { due: 1 }),
            after: () => {
                Sessions.rowsSwept = root.fullSweep;
            } },
        { path: "one with nothing begun for it now is let go at once, said",
            does: () => {
                Sessions.begunAt = Object.create(null);
            },
            meant: root.meant(["Keel: heldLost"], {}) },
        { path: "his words to a new session are said by how they begin",
            does: () => Sessions.tell(root.words, root.folder),
            meant: root.meant([`${root.wordsSaid}: heldBegun`], { started: 1, due: 1 }) },
        { path: "the same words told again while the first is due begin nothing, said",
            does: () => Sessions.tell(root.words, root.folder),
            meant: root.meant([`${root.wordsSaid}: heldAlready`], { due: 1 }) },
        { path: "other words told in the same folder are begun beside them",
            does: () => Sessions.tell("another thing", root.folder),
            meant: root.meant(["another thing: heldBegun"], { started: 1, due: 2 }) },
        // One begun with no window would never show: a window that opens
        // and goes at least says the start was tried.
        { path: "with the machine's pi found not to run a start opens a window of its own",
            does: () => {
                Sessions.piRuns = false;
                Sessions.start("QEST-PIER", root.folder, false, "Pier");
            },
            meant: root.meant([], { windows: 1, due: 2 }),
            after: () => {
                Sessions.piRuns = null;
            } },
        { path: "a start whose folder is gone opens a window of its own", does: root.adrift,
            meant: root.meant([], { windows: 1, due: 2 }) },
        { path: "pressed again it opens another, nothing held for the first",
            does: root.adrift, meant: root.meant([], { windows: 1, due: 2 }) }
    ]
    property int step: -1

    function next() {
        step += 1;
        from = { foot: footed.length, spawns: Niri.spawns.length, acts: Niri.acts.length,
            asked: nodeAsked.length };
        began = Date.now();
        steps[step].does();
    }
    function tick() {
        try {
            if (step < 0) {
                // The shell's sessions begin as they are first named, and
                // it is they that connect to the node and the address.
                Sessions.portalWords = ["ostiole", "--hold"];
                if (node.watch === null || at.greeted === 0)
                    return;
                Sessions.asksNode = (command, then) => {
                    root.nodeAsked = root.nodeAsked.concat([command.join(" ")]);
                    then(command.includes("start")
                        ? JSON.stringify({ Ok: { Started: { held: "h-start" } } }) : "");
                };
                GoToCases.desk(Sessions, Niri, [[50, 500, 5], [51, 600, 9]]);
                at.windows = [GoToCases.ostiole(9001, 500, ""), GoToCases.ostiole(9002, 600, "")];
                Sessions.ostioleStarts = true;
                next();
                return;
            }
            const one = steps[step];
            // Every end here comes of a stand-in that answers at once or
            // of the sweep a step set short.
            if (JSON.stringify(seen()) !== JSON.stringify(one.meant)
                && Date.now() - began < 10000)
                return;
            Expect.same(one.path, seen(), one.meant);
            (one.after ?? (() => {}))();
            if (step + 1 === steps.length) {
                console.log("a start says how it ends");
                Qt.exit(0);
                return;
            }
            next();
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The machine's node, stood in, telling of a session as it runs.
    GoToNode {
        id: node

        sessions: []
    }

    // The one address, stood in.
    OstiolesAt {
        id: at

        active: true
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.tick()
    }
}
