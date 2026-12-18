pragma ComponentBehavior: Bound
// Begins sessions with no window, as a row's Reopen, a start and a walk
// each do where an Ostiole is installed, and ends the hold each was begun
// in before its pi says it runs (modules/quickshell/Sessions.qml's
// endsLooked), with niri, the machine's node and the one address stood in
// (tests/stand-ins). A pi that ends as it starts says no presence, so the
// node tells the shell nothing of it, and his first Reopen Them All raised
// an ostiole and brought nothing up with no word anywhere (2026-12-15).
// The shell lists what is held here as each is begun so, and for as long
// as one has not said it runs: of one whose hold a listing named, and a
// later one names no more, it asks the node, and one the node says ended
// is said ended, in the journal and at the launcher's foot by its row's
// name or its press's, and let go, so it may be begun again at once; one
// a walk nobody pressed began is said in the journal alone. One whose
// hold the listing passes over, the node saying no end of it or only
// that how it ended can't be read, is said by nothing, as is one whose
// hold no listing ever named. A listing that
// failed, had no answer or couldn't be run at all says nothing of any,
// nor does one asked before a session was begun or begun again, nor one
// that still names its hold, whatever session its command names by then.
// One look is out at a time, its asks with it, each hold asked of once
// the one before is answered, and one wanted meanwhile is made as it
// ends. An end answered once its session is begun again says nothing of
// that begin. One that comes to run, before its start is answered or
// after, one begun longer ago than a begin is taken as begun, one begun
// again since, and a start let go by another road are looked for no
// more; one whose mark only went is looked for still.
// It exits 0 once that holds, and otherwise 1, saying what didn't. The
// check reads what the shell wrote for the line of each end.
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
    // The holds held here as the node's holder lists them, each the id
    // the node gave it, which is no session's, and the session its pi
    // was begun under: a start adds the one it answers, but while
    // `unlistable`, and a step ends one by taking it out, its holder
    // keeping how it ended (`kept`). `holdOf` is the hold each session
    // was last begun in. The node's listing passes over those in
    // `passed`, held all the same, and while `moved` names each under
    // another session, as a hold's command moves on with its pi. Those
    // in `unread` it passes over too, and says of each, asked, only
    // that how it ended can't be read.
    property var held: []
    property var holdOf: ({})
    property int mints: 0
    property var kept: []
    property var passed: []
    property var unread: []
    property bool moved: false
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
    // While `startsLater`, a start is answered only as a step says, and
    // while `asksLater` an ask of one hold (`asksOwed`).
    property bool startsLater: false
    property var startsOwed: []
    property bool asksLater: false
    property var asksOwed: []
    // A hold's record as the node prints it.
    function record(one) {
        return JSON.stringify({ id: one.id, joined: 0,
            command: ["pi", "--session", root.moved ? "s-moved-on" : one.session] });
    }
    // The holds the node's listing reaches.
    function reached() {
        return root.held.filter(one => !root.passed.concat(root.unread).includes(one.id));
    }
    // What a listing prints: a record a line; nothing where it failed,
    // as the node's prints none then.
    function listed() {
        if (root.holdsMute)
            return null;
        return root.holdsEnded !== 0 ? "" : root.reached().map(root.record).join("\n");
    }
    // What the node answers a start, the hold it began held from then.
    function starts(command) {
        const session = JSON.parse(GoToCases.startTook(command)).Ok.Started.held;
        root.mints += 1;
        const id = `h-${root.mints}`;
        root.holdOf = Object.assign({}, root.holdOf, { [session]: id });
        if (!root.unlistable)
            root.held = root.held.concat([{ id, session }]);
        return JSON.stringify({ Ok: { Started: { held: id } } });
    }
    // What the node says of the one hold `id`: its record where its
    // listing reaches it; how it ended where its holder kept that;
    // that how it ended can't be read where its kept end won't open;
    // and else only that nothing is held as it, which it says of one
    // it passes over too (mycelium/tests/ended.rs holds those two).
    function oneSaid(id, then) {
        const one = root.reached().find(hold => hold.id === id);
        if (one !== undefined)
            then(root.record(one), 0, "");
        else if (root.unread.includes(id))
            then("", 1, `mycelium: nothing is held as ${id}: it ended, but how can't be `
                + "read: Permission denied (os error 13)\n");
        else if (root.kept.includes(id))
            then("", 1, `mycelium: nothing is held as ${id}: it exited 1 at `
                + "2026-12-01T19:00:01Z, showing nothing\n");
        else
            then("", 1, `mycelium: nothing is held as ${id}; \`mycelium holds\` lists what is\n`);
    }
    function asksNode(command, then) {
        root.nodeAsked = root.nodeAsked.concat([command.join(" ")]);
        const last = command[command.length - 1];
        if (command.includes("start") && root.startsLater)
            root.startsOwed = root.startsOwed.concat([() => then(root.starts(command), 0, "")]);
        else if (command.includes("start"))
            then(root.starts(command), 0, "");
        else if (!command.includes("holds"))
            then("", 0, "");
        else if (last !== "holds" && root.asksLater)
            root.asksOwed = root.asksOwed.concat([{ hold: last, then }]);
        else if (last !== "holds")
            root.oneSaid(last, then);
        else if (root.holdsUnrun)
            then("");
        else if (root.holdsLater)
            root.holdsOwed = root.holdsOwed.concat([then]);
        else
            then(root.listed(), root.holdsEnded, "");
    }
    Connections {
        target: Sessions
        function onUnhosted(session, why) {
            root.footed = root.footed.concat([`${session.name || session.address}: ${why}`]);
        }
    }

    // How much of each had been said as the step began, and when it did.
    property var since: ({ foot: 0, asked: 0, at: 0 })
    // What came of the step: the foot's lines, the starts, the listings
    // and the asks of one hold the node was put, how many sessions are
    // due an ostiole, how many are marked begun, and whether the shell
    // still looks for one that ended unseen.
    function seen() {
        const asked = nodeAsked.slice(since.asked);
        return { foot: footed.slice(since.foot),
            started: asked.filter(put => put.includes(" start ")).length,
            lists: asked.filter(put => put.endsWith(" holds")).length,
            asks: asked.filter(put => put.includes(" holds ")).length,
            due: Object.keys(Sessions.rowsDue).length,
            marked: Object.keys(Sessions.begunAt).length, looks: Sessions.endsTimer.running };
    }
    // What a step means to have come of it, of `foot` and the rest named.
    function meant(foot, rest) {
        return Object.assign({ foot, started: 0, lists: 0, asks: 0, due: 0, marked: 0,
            looks: false }, rest);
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
        Sessions.start("QEST-KEEL", root.folder, "Keel");
    }
    // Lays each begun unseen as begun longer ago than a begin stands.
    function aged() {
        const older = Object.create(null);
        for (const id of Object.keys(Sessions.begunIn))
            older[id] = Object.assign({}, Sessions.begunIn[id], { at: Date.now() - root.longAgo });
        Sessions.begunIn = older;
    }
    // The hold each session in `ended` was last begun in ends, its
    // holder keeping how.
    function ends(ended) {
        const gone = ended.map(session => root.holdOf[session]);
        root.held = root.held.filter(one => !gone.includes(one.id));
        root.kept = root.kept.concat(gone);
    }
    // The shell's look, as its clock makes it, the holds of the
    // sessions in `ended` having ended first.
    function looks(ended) {
        root.ends(ended);
        Sessions.endsTimer.triggered();
    }
    // Each start owed its answer is answered.
    function startsIn() {
        root.startsOwed.forEach(answer => answer());
        root.startsOwed = [];
    }
    // Each ask of one hold owed its answer is answered, as the node
    // says of its hold by then, or where `mute` with no answer at all,
    // as the shell's patience tells one. An ask made as one is answered
    // is owed in its turn.
    function asksIn(mute) {
        const owed = root.asksOwed;
        root.asksOwed = [];
        owed.forEach(ask => mute ? ask.then(null) : root.oneSaid(ask.hold, ask.then));
    }
    // The node tells that the session `id` runs, held as `hold`, its
    // record the one told as `told`.
    function runs(id, hold, told) {
        node.tell({ changed: [Object.assign(GoToCases.held(Sessions.machine, id,
            `CELL${told.slice(-1)}`), { held: hold, told })] });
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
        root.holdsOwed.forEach(then => then(said, 0, ""));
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
        // Read by the hold's own id: what its command names moves on.
        { path: "a look whose listing names its hold under another session says nothing of it",
            does: () => {
                root.moved = true;
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, due: 1, marked: 1, looks: true }),
            after: () => {
                root.moved = false;
            } },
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
        // A listing that names a hold no more doesn't say it ended: the
        // node's passes one over where its record can't be read as it
        // looks. Taken by that alone, a session whose pi was loading
        // was said ended and let go, and his next press began a second.
        { path: "a look whose listing passes its hold over, the node saying no end of it, "
            + "says nothing of it",
            does: () => {
                root.passed = [root.holdOf["01-keel"]];
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, asks: 1, due: 1, marked: 1, looks: true }),
            after: () => {
                root.passed = [];
            } },
        { path: "its hold listed no more and said ended by the node, it is said ended at "
            + "the foot and let go",
            does: () => root.looks(["01-keel"]),
            meant: root.meant(["01-keel: heldEnded"], { lists: 1, asks: 1 }) },
        { path: "with none begun unseen a look asks the node nothing",
            does: () => root.looks([]), meant: root.meant([], {}) },
        // Let go, its mark with it: left marked, his Reopen on its row
        // was answered as opening for five minutes and began nothing.
        { path: "pressed again at once, its row's Reopen begins it again",
            does: () => root.reopens("01-keel"), meant: root.begun([], { due: 1 }) },
        { path: "it comes to run, and is looked for no more",
            does: () => root.runs("01-keel", root.holdOf["01-keel"], "0000000000000001"),
            meant: root.meant([], {}),
            after: () => {
                root.held = [];
            } },
        { path: "a start is begun with no window, looked for from then",
            does: root.keel, meant: root.begun(["Keel: heldBegun"], { due: 1 }) },
        // Said once, as ended: let go by its mark alone, the foot said
        // beside it that nothing runs for it.
        { path: "its hold listed no more, the start is said ended at the foot, once",
            does: () => root.looks(root.held.map(one => one.session)),
            meant: root.meant(["Keel: heldEnded"], { lists: 1, asks: 1 }) },
        { path: "the same start pressed then begins another",
            does: root.keel, meant: root.begun(["Keel: heldBegun"], { due: 1 }) },
        // Let go by another road, which says its own end at the foot:
        // the look says nothing more of it, its hold gone as well.
        { path: "that one due an ostiole no more is looked for no more, and not said ended",
            does: () => {
                Sessions.rowsDue = Object.create(null);
                root.looks(root.held.map(one => one.session));
            },
            meant: root.meant([], { lists: 1, marked: 1 }),
            after: () => {
                Sessions.begunAt = Object.create(null);
            } },
        { path: "a walk he asked for begins one with no window, looked for from then",
            does: () => root.walks("02-yard", {}), meant: root.begun([], {}) },
        { path: "its hold listed no more, the walk's one is said ended at the foot",
            does: () => root.looks(["02-yard"]),
            meant: root.meant(["02-yard: heldEnded"], { lists: 1, asks: 1 }) },
        { path: "the boot's own walk begins one with no window, looked for from then",
            does: () => root.walks("03-wharf", { untold: true }), meant: root.begun([], {}) },
        { path: "its hold listed no more, that one is said ended in the journal alone",
            does: () => root.looks(["03-wharf"]),
            meant: root.meant([], { lists: 1, asks: 1 }) },
        // Its record says it runs before its start is answered, so
        // nothing takes it from those looked for as it comes to run:
        // looked for on, its hold ending within the time of a begin
        // was said as a session that ended as it started, while it ran.
        { path: "a walk begins one whose start is not yet answered",
            does: () => {
                root.startsLater = true;
                root.walks("06-early", {});
            },
            meant: root.meant([], { started: 1, lists: 1, marked: 1 }) },
        { path: "its pi says it runs before its start is answered",
            does: () => root.runs("06-early", "h-early", "0000000000000002"),
            meant: root.meant([], {}) },
        { path: "its start answered then, the look as it is begun looks for it no more",
            does: root.startsIn,
            meant: root.meant([], { lists: 1 }),
            after: () => {
                root.startsLater = false;
                root.held = [];
            } },
        // One is looked for only while the mark it was begun under
        // stands: looked for past it, the end of the hold it was begun
        // in first let go the mark of the begin under way, and said
        // that one ended as it began.
        { path: "a walk begins one more",
            does: () => root.walks("07-again", {}), meant: root.begun([], {}) },
        { path: "its mark gone and its hold ended, it is begun again, that start not yet "
            + "answered, and is looked for no more by its first hold",
            does: () => {
                Sessions.begunAt = Object.create(null);
                root.ends(["07-again"]);
                root.startsLater = true;
                root.walks("07-again", {});
            },
            meant: root.meant([], { started: 1, lists: 1, marked: 1 }) },
        { path: "a look then lets go nothing of the begin under way",
            does: () => root.looks([]), meant: root.meant([], { marked: 1 }) },
        { path: "that start answered, it is looked for by the hold it is begun in now",
            does: root.startsIn,
            meant: root.meant([], { lists: 1, marked: 1, looks: true }),
            after: () => {
                root.startsLater = false;
            } },
        { path: "that hold ended, it is said ended at the foot and let go",
            does: () => root.looks(["07-again"]),
            meant: root.meant(["07-again: heldEnded"], { lists: 1, asks: 1 }) },
        { path: "a walk begins a first of two",
            does: () => root.walks("04-first", {}), meant: root.begun([], {}) },
        // A listing asked before a session was begun can't name the hold
        // it was begun in since: judged by it, one begun as a look was
        // out was said ended as it began. One look is out at a time, so
        // the look as the second is begun waits on the one out.
        { path: "a second is begun while a look is out, and no second look is made beside it",
            does: () => root.looksOut(() => root.walks("05-second", {})),
            meant: root.begun([], { lists: 2, marked: 2 }) },
        { path: "that look's answer, naming the first's hold alone, says nothing of the "
            + "second, and the look owed is made then",
            does: () => root.looksIn(root.record(root.held[0])),
            meant: root.meant([], { lists: 1, marked: 2, looks: true }) },
        { path: "the look after it finds the second's hold gone, and says that one ended",
            does: () => root.looks(["05-second"]),
            meant: root.meant(["05-second: heldEnded"],
                { lists: 1, asks: 1, marked: 1, looks: true }) },
        // Begun again, it stands in another hold than the look out was
        // asked of: judged by that look, the first's end was said of it.
        { path: "the first, its hold ended, is begun again while a look is out",
            does: () => root.looksOut(() => {
                root.ends(["04-first"]);
                root.walks("04-first", {});
            }),
            meant: root.begun([], { lists: 2 }) },
        { path: "that look's answer, naming no hold, says nothing of the one begun since",
            does: () => root.looksIn(""),
            meant: root.meant([], { lists: 1, marked: 1, looks: true }) },
        // Absence alone says nothing: taken as ended, one whose hold
        // stands where the listing doesn't reach was let go, and his
        // next press began a second pi on its log.
        { path: "a walk begins one whose hold no listing ever names",
            does: () => {
                root.unlistable = true;
                root.walks("08-unlisted", {});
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
            meant: root.meant([], { lists: 1, marked: 2 }),
            after: () => {
                Sessions.begunAt = Object.create(null);
                root.held = [];
            } },
        // An ask of one hold is a program run, out for as long as a
        // node that hangs keeps it: answered once its session is begun
        // again, the first hold's end would let go that begin's mark
        // and say it ended as it began.
        { path: "a walk begins one whose hold's ask will be left out",
            does: () => root.walks("09-late", {}), meant: root.begun([], {}) },
        { path: "its hold ended, a look asks the node of it, that ask left out",
            does: () => {
                root.asksLater = true;
                root.looks(["09-late"]);
            },
            meant: root.meant([], { lists: 1, asks: 1, marked: 1, looks: true }) },
        { path: "begun again with that ask out, its mark gone as its pi said it ended, no "
            + "look is made beside the one out",
            does: () => {
                Sessions.begunAt = Object.create(null);
                root.walks("09-late", {});
            },
            meant: root.begun([], { lists: 1 }) },
        { path: "that ask answered then, the node saying the first hold ended, lets go "
            + "nothing of the begin made since, and the look owed is made",
            does: () => root.asksIn(false),
            meant: root.meant([], { lists: 1, marked: 1, looks: true }),
            after: () => {
                root.asksLater = false;
            } },
        { path: "the hold it is begun in now ended, it is said ended at the foot",
            does: () => root.looks(["09-late"]),
            meant: root.meant(["09-late: heldEnded"], { lists: 1, asks: 1 }) },
        // Each hold a look names no more is asked of in turn, the next
        // once the one before is answered, whatever that answer is.
        { path: "a walk begins one whose hold a listing will pass over",
            does: () => root.walks("10-passed", {}), meant: root.begun([], {}) },
        { path: "a walk begins another beside it",
            does: () => root.walks("11-ended", {}), meant: root.begun([], { marked: 2 }) },
        { path: "a look that names neither's hold asks the node of the first alone, that "
            + "ask left out",
            does: () => {
                root.asksLater = true;
                root.passed = [root.holdOf["10-passed"]];
                root.looks(["11-ended"]);
            },
            meant: root.meant([], { lists: 1, asks: 1, marked: 2, looks: true }) },
        { path: "the first's ask answered with its record, read after all, says nothing of "
            + "it, and the second is asked of",
            does: () => {
                root.passed = [];
                root.asksIn(false);
            },
            meant: root.meant([], { asks: 1, marked: 2, looks: true }) },
        { path: "the second's ask given no answer says nothing of it",
            does: () => root.asksIn(true),
            meant: root.meant([], { marked: 2, looks: true }),
            after: () => {
                root.asksLater = false;
            } },
        { path: "that look over, the next asks of the second again, and it is said ended",
            does: () => root.looks([]),
            meant: root.meant(["11-ended: heldEnded"],
                { lists: 1, asks: 1, marked: 1, looks: true }) },
        { path: "the first's hold ended, it is said ended too",
            does: () => root.looks(["10-passed"]),
            meant: root.meant(["10-passed: heldEnded"], { lists: 1, asks: 1 }) },
        // A pi that says it ended as it started takes its mark with
        // it: looked for no more as the mark went, its end was said at
        // no foot.
        { path: "a walk begins one whose pi will say it ended",
            does: () => root.walks("12-closed", {}), meant: root.begun([], {}) },
        { path: "its mark gone, none begun since, and its hold ended, it is said ended at "
            + "the foot all the same",
            does: () => {
                Sessions.begunAt = Object.create(null);
                root.looks(["12-closed"]);
            },
            meant: root.meant(["12-closed: heldEnded"], { lists: 1, asks: 1 }) },
        // That how a hold ended can't be read is said wherever its kept
        // end won't open, one being there or not: taken as an end, a
        // session whose pi was loading was let go.
        { path: "a walk begins one whose end the node can't read",
            does: () => root.walks("13-unread", {}), meant: root.begun([], {}) },
        { path: "its hold named no more, the node saying only that how it ended can't be "
            + "read, says nothing of it",
            does: () => {
                root.unread = [root.holdOf["13-unread"]];
                root.looks([]);
            },
            meant: root.meant([], { lists: 1, asks: 1, marked: 1, looks: true }),
            after: () => {
                root.unread = [];
            } },
        { path: "its hold ended, the node saying how, it is said ended at the foot",
            does: () => root.looks(["13-unread"]),
            meant: root.meant(["13-unread: heldEnded"], { lists: 1, asks: 1 }) }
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
                GoToCases.undecided(Sessions);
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
