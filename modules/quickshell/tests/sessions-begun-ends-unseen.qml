pragma ComponentBehavior: Bound
// Begins sessions with no window, as a row's Reopen, a start and a walk
// each do where an Ostiole is installed, and ends the hold each was begun
// in before its pi says it runs (modules/quickshell/Sessions.qml's
// endsLooked), with niri, the machine's node and the one address stood in
// (tests/stand-ins). A pi that ends as it starts says no presence, so the
// node tells the shell nothing of it, and his first Reopen Them All raised
// an ostiole and brought nothing up with no word anywhere (2026-12-15).
// The shell lists what is held here as each is begun so, and for as long
// as one has not said it runs: one whose hold a listing named, and a
// later one names no more, is said ended, in the journal and at the
// launcher's foot by its row's name or its press's, and let go, so it may
// be begun again at once; one a walk nobody pressed began is said in the
// journal alone. A listing that failed, had no answer or couldn't be run
// at all says nothing of any, nor does one asked before a session was
// begun or begun again, nor one that still names its hold; and one whose
// hold no listing ever named is said by nothing. One that comes to run, one begun longer ago than a
// begin is taken as begun, and a start let go by another road, which said
// its own end, are looked for no more. It exits 0 once that holds, and
// otherwise 1, saying what didn't. The check reads what the shell wrote
// for the line of each end.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

ShellRoot {
    id: root

    // A folder that is there, for each session begun to be found in.
    readonly property string folder: `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`
    // Longer ago than a session begun is taken as begun (Reopening.js).
    readonly property int longAgo: 6 * 60 * 1000

    // What the launcher's foot was told, each as its name and its why.
    property var footed: []
    // Each ask the node was put.
    property var nodeAsked: []
    // The holds held here, by id, as the node's holder lists them: a
    // start adds the one it answers, but while `unlistable`, and a step
    // ends one by taking it out.
    property var held: []
    property bool unlistable: false
    // How a listing's program ends, whether it has no answer at all, and
    // whether it couldn't be run, which the shell's own asking tells as
    // nothing printed and no end. While `holdsLater`, a listing is
    // answered only as a step says (`holdsOwed`).
    property int holdsEnded: 0
    property bool holdsMute: false
    property bool holdsUnrun: false
    property bool holdsLater: false
    property var holdsOwed: []
    // What a listing prints: a record a line, each hold's pi begun under
    // the session it is named as, which is how the stand-in answers a
    // start; nothing where it failed, as the node's prints none then.
    function listed() {
        if (root.holdsMute)
            return null;
        return root.holdsEnded !== 0 ? "" : root.held.map(id => JSON.stringify({ id,
            command: ["pi", "--session", id], joined: 0 })).join("\n");
    }
    // What the node answers a start, the hold it began held from then.
    function starts(command) {
        const took = GoToCases.startTook(command);
        if (!root.unlistable)
            root.held = root.held.concat([JSON.parse(took).Ok.Started.held]);
        return took;
    }
    function asksNode(command, then) {
        root.nodeAsked = root.nodeAsked.concat([command.join(" ")]);
        if (command.includes("start"))
            then(root.starts(command), 0);
        else if (!command.includes("holds"))
            then("", 0);
        else if (root.holdsUnrun)
            then("");
        else if (root.holdsLater)
            root.holdsOwed = root.holdsOwed.concat([then]);
        else
            then(root.listed(), root.holdsEnded);
    }
    Connections {
        target: Sessions
        function onUnhosted(session, why) {
            root.footed = root.footed.concat([`${session.name || session.address}: ${why}`]);
        }
    }

    // How much of each had been said as the step began, and when it did.
    property var since: ({ foot: 0, asked: 0, at: 0 })
    // What came of the step: the foot's lines, the starts and the
    // listings the node was asked, how many sessions are due an ostiole,
    // how many are marked begun, and whether the shell still looks for
    // one that ended unseen.
    function seen() {
        const asked = nodeAsked.slice(since.asked);
        return { foot: footed.slice(since.foot),
            started: asked.filter(put => put.includes(" start ")).length,
            lists: asked.filter(put => put.includes(" holds")).length,
            due: Object.keys(Sessions.rowsDue).length,
            marked: Object.keys(Sessions.begunAt).length, looks: Sessions.endsTimer.running };
    }
    // What a step means to have come of it, of `foot` and the rest named.
    function meant(foot, rest) {
        return Object.assign({ foot, started: 0, lists: 0, due: 0, marked: 0, looks: false }, rest);
    }
    // What a begin with no window means: one start, a listing before it
    // and the shell's look as it is begun, and looked for from then.
    function begun(foot, rest) {
        return root.meant(foot, Object.assign({ started: 1, lists: 2, marked: 1, looks: true },
            rest));
    }
    // A row's Reopen of the session `id`, and a walk's begin of it, as
    // his Reopen Them All begins each with an Ostiole installed.
    function reopens(id) {
        Sessions.reopen({ id, cwd: root.folder }, () => {});
    }
    function walks(id, more) {
        Sessions.reopenedHeld(Object.assign({ id, cwd: root.folder }, more), root.folder, "");
    }
    function keel() {
        Sessions.start("QEST-KEEL", root.folder, false, "Keel");
    }
    // Lays each begun unseen as begun longer ago than a begin stands.
    function aged() {
        const older = Object.create(null);
        for (const id of Object.keys(Sessions.begunIn))
            older[id] = Object.assign({}, Sessions.begunIn[id], { at: Date.now() - root.longAgo });
        Sessions.begunIn = older;
    }
    // The shell's look, as its clock makes it, the holds in `ended`
    // having ended first.
    function looks(ended) {
        root.held = root.held.filter(id => !ended.includes(id));
        Sessions.endsTimer.triggered();
    }
    // A look left out, unanswered, and then what `does` begins.
    function looksOut(does) {
        root.holdsLater = true;
        root.looks([]);
        root.holdsLater = false;
        does();
    }
    // That look answered as `said`.
    function looksIn(said) {
        root.holdsOwed.forEach(then => then(said, 0));
        root.holdsOwed = [];
    }

    // Each in turn: `does` begins one or lays what ends it, `meant` is
    // what came of it, and `after` puts back what it set.
    readonly property var steps: [
        { path: "a row's Reopen begins its session with no window, looked for from then",
            does: () => root.reopens("01-keel"), meant: root.begun([], { due: 1 }) },
        { path: "a look that finds its hold listed still says nothing of it",
            does: () => root.looks([]),
            meant: root.meant([], { lists: 1, due: 1, marked: 1, looks: true }) },
        // A listing that failed lists nothing, as one where nothing is
        // held does, and one with no answer tells neither.
        { path: "a look whose listing failed, naming no hold, says nothing of it",
            does: () => {
                root.holdsEnded = 77;
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, due: 1, marked: 1, looks: true }),
            after: () => {
                root.holdsEnded = 0;
            } },
        { path: "a look whose listing had no answer says nothing of it",
            does: () => {
                root.holdsMute = true;
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, due: 1, marked: 1, looks: true }),
            after: () => {
                root.holdsMute = false;
            } },
        // Read by its words, as it is before a begin, such a listing
        // said nothing is held: each hold once named was said ended and
        // its mark let go, while its pi may run.
        { path: "a look whose listing couldn't be run at all says nothing of it",
            does: () => {
                root.holdsUnrun = true;
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, due: 1, marked: 1, looks: true }),
            after: () => {
                root.holdsUnrun = false;
            } },
        { path: "its hold listed no more, it is said ended at the foot and let go",
            does: () => root.looks(["01-keel"]),
            meant: root.meant(["01-keel: heldEnded"], { lists: 1 }) },
        { path: "with none begun unseen a look asks the node nothing",
            does: () => root.looks([]), meant: root.meant([], {}) },
        // Let go, its mark with it: left marked, his Reopen on its row
        // was answered as opening for five minutes and began nothing.
        { path: "pressed again at once, its row's Reopen begins it again",
            does: () => root.reopens("01-keel"), meant: root.begun([], { due: 1 }) },
        { path: "it comes to run, and is looked for no more",
            does: () => node.tell({ changed: [Object.assign(GoToCases.held(Sessions.machine,
                "01-keel", "KEELED"), { told: "0000000000000001" })] }),
            meant: root.meant([], {}),
            after: () => {
                root.held = [];
            } },
        { path: "a start is begun with no window, looked for from then",
            does: root.keel, meant: root.begun(["Keel: heldBegun"], { due: 1 }) },
        // Said once, as ended: let go by its mark alone, the foot said
        // beside it that nothing runs for it.
        { path: "its hold listed no more, the start is said ended at the foot, once",
            does: () => root.looks(root.held),
            meant: root.meant(["Keel: heldEnded"], { lists: 1 }) },
        { path: "the same start pressed then begins another",
            does: root.keel, meant: root.begun(["Keel: heldBegun"], { due: 1 }) },
        // Let go by another road, which said its own end at the foot:
        // the look says nothing more of it, its hold gone as well.
        { path: "that one let go as its mark goes is said so, and not as ended beside it",
            does: () => {
                Sessions.begunAt = Object.create(null);
                root.looks(root.held);
            },
            meant: root.meant(["Keel: heldLost"], { lists: 1 }) },
        { path: "a walk he asked for begins one with no window, looked for from then",
            does: () => root.walks("02-yard", {}), meant: root.begun([], {}) },
        { path: "its hold listed no more, the walk's one is said ended at the foot",
            does: () => root.looks(["02-yard"]),
            meant: root.meant(["02-yard: heldEnded"], { lists: 1 }) },
        { path: "the boot's own walk begins one with no window, looked for from then",
            does: () => root.walks("03-wharf", { untold: true }), meant: root.begun([], {}) },
        { path: "its hold listed no more, that one is said ended in the journal alone",
            does: () => root.looks(["03-wharf"]), meant: root.meant([], { lists: 1 }) },
        { path: "a walk begins a first of two",
            does: () => root.walks("04-first", {}), meant: root.begun([], {}) },
        // A listing asked before a session was begun can't name the hold
        // it was begun in since: judged by it, one begun as a look was
        // out was said ended as it began.
        { path: "a second is begun while a look is out",
            does: () => root.looksOut(() => root.walks("05-second", {})),
            meant: root.begun([], { lists: 3, marked: 2 }) },
        { path: "that look's answer, naming the first's hold alone, says nothing of the second",
            does: () => root.looksIn(JSON.stringify({ id: "04-first" })),
            meant: root.meant([], { marked: 2, looks: true }) },
        { path: "the look after it finds the second's hold gone, and says that one ended",
            does: () => root.looks(["05-second"]),
            meant: root.meant(["05-second: heldEnded"], { lists: 1, marked: 1, looks: true }) },
        // Begun again, it stands in another hold than the look out was
        // asked of: judged by that look, the first's end was said of it.
        { path: "the first, its hold ended, is begun again while a look is out",
            does: () => root.looksOut(() => {
                root.held = [];
                root.walks("04-first", {});
            }),
            meant: root.begun([], { lists: 3 }) },
        { path: "that look's answer, naming no hold, says nothing of the one begun since",
            does: () => root.looksIn(""),
            meant: root.meant([], { marked: 1, looks: true }) },
        // Absence alone says nothing: taken as ended, one whose hold
        // stands where the listing doesn't reach was let go, and his
        // next press began a second pi on its log.
        { path: "a walk begins one whose hold no listing ever names",
            does: () => {
                root.unlistable = true;
                root.walks("06-unlisted", {});
            },
            meant: root.begun([], { marked: 2 }),
            after: () => {
                root.unlistable = false;
            } },
        { path: "a look that names no hold of it, none having named one, says nothing of it",
            does: () => root.looks([]),
            meant: root.meant([], { lists: 1, marked: 2, looks: true }) },
        // A pi that hangs keeps its hold: past the time a begin is taken
        // as begun each is looked for no more, said by nothing as
        // before, the first's hold gone by then or not.
        { path: "those begun longer ago than a begin stands are looked for no more, unsaid",
            does: () => {
                root.aged();
                root.looks(["04-first"]);
            },
            meant: root.meant([], { lists: 1, marked: 2 }) }
    ]
    property int step: -1

    function next() {
        step += 1;
        since = { foot: footed.length, asked: nodeAsked.length, at: Date.now() };
        steps[step].does();
    }
    function tick() {
        try {
            if (step < 0) {
                // Laid as the start's case lays its own, each look here
                // the case's, the shell's clock out of reach (desk).
                Sessions.portalWords = ["ostiole", "--hold"];
                if (node.watch === null || at.greeted === 0)
                    return;
                Sessions.asksNode = root.asksNode;
                GoToCases.desk(Sessions, Niri, [[50, 500, 5], [51, 600, 9]]);
                at.windows = [GoToCases.ostiole(9001, 500, ""), GoToCases.ostiole(9002, 600, "")];
                next();
                return;
            }
            const one = steps[step];
            if (!GoToCases.stepEnded(seen(), one.meant, since.at))
                return;
            Expect.same(one.path, seen(), one.meant);
            (one.after ?? (() => {}))();
            if (step + 1 === steps.length) {
                console.log("a session begun that ends unseen says so");
                Qt.exit(0);
                return;
            }
            next();
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The case's own clock: each look at what a step left is made here,
    // the shell's own being out of reach.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.tick()
    }

    // The one address, stood in.
    OstiolesAt {
        id: at

        active: true
    }

    // The machine's node, stood in, telling of a session as it runs.
    GoToNode {
        id: node

        sessions: []
    }
}
