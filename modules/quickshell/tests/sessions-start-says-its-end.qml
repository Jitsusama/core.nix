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
// shown then; that it is up with nothing raised, where a key or the
// pointer of his came since the press, though it went still again, or
// where nothing was heard of his keys yet; and that it never was, as it
// is let go, late or with nothing begun for it, each said apart since
// what he can do differs. Keys in use from before the press and through
// it hold nothing back. One that says a start's id, or his words',
// but began before the press, or that sits in another hold than the
// one its start answered,
// is not taken for the session the press began; one a host of pi's
// runs, or one listed in no hold at all, is taken by when its pi began.
// A press that asks to hear its end is told it once,
// by one word. The same start pressed while the first is due
// begins nothing, said, and so does one pressed once the first was said
// not shown yet while the first is held still, or while the listing
// of what is held had no answer or failed; it begins another once
// the first is due no more, or is held no more, the first then let go
// in the journal alone; words are said by how they begin. Where the machine's pi is
// found not to run, or the folder is gone, a window of its own opens as
// it did and nothing is held for it. It exits 0 once that holds, and
// otherwise 1, saying what didn't. The check reads what the shell wrote
// for the lines of each end.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // A folder that is there, for each session started to begin in.
    readonly property string folder: `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`
    // His words to a new session, longer than the foot says them.
    readonly property string words: "carry this on, and on past what the foot says"
    readonly property string wordsSaid: "carry this on, and on pa"
    // Longer ago than a session begun is taken as begun (Reopening.js).
    readonly property int longAgo: 6 * 60 * 1000
    // How far ahead of now a press is laid where its step stands inside
    // the second and a half a press's own keys are given: laid at now,
    // the step's two asks of the address raced that bound on a busy
    // builder (a council, 2026-12-15). The bound's edge is held by
    // figures (reads), on no clock, to the millisecond, and the press
    // the shell hands that rule by two steps laid a millisecond apart
    // at it; the now it hands at a press made now is held by no step,
    // until the shell reads a clock a case can lay.
    readonly property int ahead: 60 * 60 * 1000
    // How often the shell looks for one due that never came to run, in
    // the step that waits for that, and the shell's own, put back after.
    readonly property int shortSweep: 200
    property int fullSweep: 0
    // How far short of a start's time a press is laid for the shell's
    // clock to end it, and how far past it for a look after.
    readonly property int short: 300

    // What the launcher's foot was told, each as its name and its why.
    property var footed: []
    // Each end a press that asked to hear its own was told.
    property var ends: []
    // Each ask the node was put.
    property var nodeAsked: []
    // What is held here, as the node's holder lists it: a record a line,
    // or null for a listing that had no answer. While `holdsLater`, a
    // listing is answered only as the step says (`holdsOwed`).
    property var holdsSaid: ""
    // How that listing ended, as its program's exit: 0 where done.
    property int holdsEnded: 0
    // The shell's own asking, which the stand-in here replaces.
    property var realAsks: null
    property bool holdsLater: false
    property var holdsOwed: []
    // While `startsLater`, a start is answered only as the step says
    // (`startsOwed`), as a node that waits for room answers one.
    property bool startsLater: false
    property var startsOwed: []
    // What a start is answered where that is not a start taken: null
    // where each is taken.
    property var startsSaid: null
    // A hold's line of that list, its pi begun under the session `id`.
    function holding(hold, id) {
        return JSON.stringify({ id: hold, command: ["pi", "--session-id", id], joined: 0 });
    }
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
    property var from: ({ foot: 0, spawns: 0, acts: 0, asked: 0, ends: 0, shows: 0 })
    property double began: 0
    // The words an ostiole is opened by, before its cell.
    readonly property string onto: "ostiole --hold -- "
    // What came of the step: the foot's lines, the windows of their own
    // opened, the ostioles opened, each by its cell and whether without
    // the focus, the windows raised, the starts the node was asked, the
    // ends told a press that asked, and how many sessions are due an
    // ostiole. A step that names what was shown is held to each show
    // the address was asked, since a raise names the window alone,
    // which two sessions shown in one ostiole share (a council,
    // 2026-12-15).
    function seen() {
        const spawned = Niri.spawns.slice(from.spawns);
        const shown = steps[step].meant.shown ? { shown: at.shows.slice(from.shows) } : {};
        return Object.assign({ foot: footed.slice(from.foot),
            windows: spawned.filter(one => one.includes("pi-session") && !one.includes(onto))
                .length,
            ostioles: spawned.filter(one => one.includes(onto)).map(one => one.split(onto)[1]
                + (one.startsWith("env -u XDG_ACTIVATION_TOKEN ") ? ", unfocused" : "")),
            raised: Niri.acts.slice(from.acts).filter(act => act.FocusWindow)
                .map(act => act.FocusWindow.id),
            started: nodeAsked.slice(from.asked).filter(put => put.includes(" start ")).length,
            ends: ends.slice(from.ends), due: Object.keys(Sessions.rowsDue).length }, shown);
    }
    // What a step means to have come of it, of `foot` and the rest named.
    function meant(foot, rest) {
        return Object.assign({ foot, windows: 0, ostioles: [], raised: [], started: 0,
            ends: [], due: 0 }, rest);
    }
    // Shows the session at STARTED as for a press made at the instant
    // `at` that asks to hear its end, as a Go To through this road
    // will, the press named `act` where a step's line must be its own;
    // `hearsAgo` lays that press the span `ago` before now.
    function hearsAt(at, act) {
        Sessions.rowShown(Sessions.running.find(one => one.address === "STARTED"),
            { act: act ?? "a press that hears", at, from: Sessions.keysAt(),
                ended: word => {
                    root.ends = root.ends.concat([word]);
                } });
    }
    function hearsAgo(ago) {
        root.hearsAt(Date.now() - ago);
    }
    // The two ostioles that run, the first on the cell at `address`.
    function open(address) {
        return [GoToCases.ostiole(9001, 500, address), GoToCases.ostiole(9002, 600, "")];
    }
    // Lays the press of the one due as `id` as made `ago` before now.
    function aged(id, ago) {
        const older = Object.assign({}, Sessions.rowsDue[id], { at: Date.now() - ago });
        Sessions.rowsDue = Object.assign(Object.create(null), Sessions.rowsDue, { [id]: older });
    }
    // What the node tells of `id` running at `address`, stamped past its
    // last, its pi begun at `started` where that is said.
    property int tellings: 0
    function told(id, address, started) {
        tellings += 1;
        const one = GoToCases.held(Sessions.machine, id, address);
        if (started !== undefined)
            one.presence.owner = { startedAt: started };
        return Object.assign(one, { told: String(tellings).padStart(16, "0") });
    }
    function runs(id, address, started) {
        node.tell({ changed: [root.told(id, address, started)] });
    }
    function keel() {
        Sessions.start("QEST-KEEL", root.folder, false, "Keel");
    }
    function adrift() {
        Sessions.start("QEST-ADRIFT", `${root.folder}-given-back`, false, "Adrift");
    }
    function yard() {
        Sessions.start("QEST-YARD", root.folder, false, "Yard");
    }
    function wharf() {
        Sessions.start("QEST-WHARF", root.folder, false, "Wharf");
    }

    // Each press in turn: `does` presses it or lays what ends it, `meant`
    // is what came of it, and `after` puts back what it set.
    readonly property var steps: [
        // With no window to say the first took, a second Return began a
        // second session beside it: pressed twice at once, the second
        // comes while the first's folder is still looked for.
        { path: "a start pressed twice at once is begun once, each press said at the foot",
            does: () => {
                root.keel();
                root.keel();
            },
            meant: root.meant(["Keel: heldAlready", "Keel: heldBegun"], { started: 1, due: 1 }) },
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
        // A pi slow to load is not one that died: begun again whenever
        // the first was said not shown yet, each press past it began one
        // more beside a pi still coming, two sessions on the one quest.
        { path: "pressed once the first was said not shown yet, its hold standing, begins nothing",
            does: () => {
                root.holdsSaid = root.holding("h-keel", root.minted[0]);
                root.keel();
            },
            meant: root.meant(["Keel: heldAlready"], { due: 2 }) },
        { path: "the first comes to run after all: said so, and shown in an ostiole",
            does: () => root.runs(root.minted[0], "STARTED"),
            meant: root.meant(["Keel: heldCame"], { raised: [51], due: 1 }),
            after: () => {
                root.holdsSaid = "";
            } },
        { path: "the same start pressed once the one before is shown begins another",
            does: root.keel, meant: root.meant(["Keel: heldBegun"], { started: 1, due: 2 }) },
        { path: "that one too is said not shown yet in a start's time",
            does: () => root.aged(root.minted[2], Sessions.startsWithin - root.short),
            meant: root.meant(["Keel: heldUnseen"], { due: 2 }) },
        // A listing with no answer tells neither a pi still coming nor
        // one that died.
        { path: "pressed then with what is held listed to no answer, the same start begins nothing",
            does: () => {
                root.holdsSaid = null;
                root.keel();
            },
            meant: root.meant(["Keel: heldAlready"], { due: 2 }),
            after: () => {
                root.holdsSaid = "";
            } },
        // A listing that failed lists nothing, as one where nothing is
        // held does: the node's ends as refused where the folder of
        // holds can't be read. Read by its words alone, a second was
        // begun beside a first still held (a council, 2026-12-15).
        { path: "pressed then with what is held listed to a failure, the same start begins nothing",
            does: () => {
                root.holdsEnded = 77;
                root.keel();
            },
            meant: root.meant(["Keel: heldAlready"], { due: 2 }),
            after: () => {
                root.holdsEnded = 0;
            } },
        // The shell's own asking, run for once: what a program printed,
        // how it ended and what it wrote of its failing are told together,
        // whichever Quickshell says first. Heard as an end is, waited on.
        { path: "the shell's own asking tells what a program printed, how it ended and what "
            + "it wrote of its failing",
            does: () => root.realAsks(["sh", "-c", "printf held; printf why >&2; exit 77"],
                (text, ended, said) => {
                    root.ends = root.ends.concat([`${text} ${ended} ${said}`]);
                }),
            meant: root.meant([], { ends: ["held 77 why"], due: 2 }) },
        // A listing that failed part way may still name the hold that
        // runs the first: that much it tells, so the hold is said.
        { path: "a listing that failed yet names the hold that runs the first says that hold",
            does: () => {
                root.holdsSaid = root.holding("h-kept", root.minted[2]);
                root.holdsEnded = 3;
                root.keel();
            },
            meant: root.meant(["Keel: heldAlready"], { due: 2 }),
            after: () => {
                root.holdsSaid = "";
                root.holdsEnded = 0;
            } },
        // Ended by a signal, a program has no exit of its own to tell.
        { path: "the shell's own asking tells an end by a signal as no exit",
            does: () => root.realAsks(["sh", "-c", "printf held; kill -KILL $$"], (text, ended) => {
                root.ends = root.ends.concat([`${text} ${ended}`]);
            }),
            meant: root.meant([], { ends: ["held -1"], due: 2 }) },
        // A pi that died unseen left every press of its start refused
        // for five minutes. The one passed over is let go as the next is
        // begun: left due, the foot said it never came up, under the
        // name of the one that did. A press that comes while what is
        // held is still listed begins nothing beside it.
        { path: "pressed twice with nothing held for it any more, the same start begins one other",
            does: () => {
                root.holdsLater = true;
                root.keel();
                root.keel();
                root.holdsLater = false;
                root.holdsOwed.forEach(then => then(""));
                root.holdsOwed = [];
            },
            meant: root.meant(["Keel: heldAlready", "Keel: heldBegun"], { started: 1, due: 2 }) },
        { path: "pressed again while that one is fresh, the same start begins nothing",
            does: root.keel, meant: root.meant(["Keel: heldAlready"], { due: 2 }) },
        { path: "the one passed over is shown by no hand of the shell's, the one begun for it is",
            does: () => node.tell({ changed: [root.told(root.minted[2], "PASSED"),
                root.told(root.minted[3], "PROMPT")] }),
            meant: root.meant([], { raised: [51], due: 1 }) },
        { path: "the same start pressed once those before are shown begins another",
            does: root.keel, meant: root.meant(["Keel: heldBegun"], { started: 1, due: 2 }) },
        // Long past a start's time too, so it is said not shown yet first.
        { path: "one whose pi never says it runs is said not shown as it is let go",
            does: () => {
                root.fullSweep = Sessions.rowsSwept;
                Sessions.rowsSwept = root.shortSweep;
                root.aged(root.minted[1], root.longAgo);
            },
            meant: root.meant(["Lead: heldUnseen", "Lead: heldLate"], { due: 1 }),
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
            does: root.adrift, meant: root.meant([], { windows: 1, due: 2 }) },
        { path: "one more start is begun with no window",
            does: () => Sessions.start("QEST-MOOR", root.folder, false, "Moor"),
            meant: root.meant(["Moor: heldBegun"], { started: 1, due: 3 }) },
        // He doesn't want anything stopping his typing (Joel, 2026-12-14),
        // in whatever window. His keys are laid gone still a millisecond
        // past the letting go of the press the start itself made, so the
        // press its own road hands the rule is held on no clock: handed
        // a second late, this was raised (a council, 2026-12-15). They
        // come into use after, for the steps that follow.
        { path: "its pi runs after a key of his came: shown, nothing raised, and said up",
            does: () => {
                Sessions.keysTouch = { inUse: false, came: 1,
                    went: Sessions.rowsDue[root.minted[7]].at + 501 };
                root.runs(root.minted[7], "MOORED");
            },
            meant: root.meant(["Moor: heldBehind"], { ostioles: ["MOORED, unfocused"], due: 2 }),
            after: () => {
                Sessions.keysInUse = true;
            } },
        { path: "a press that asks is told one opened without the focus, his keys in use",
            does: () => root.hearsAgo(5000),
            meant: root.meant(["STARTED: heldBehind"],
                { ostioles: ["STARTED, unfocused"], ends: ["behind"], due: 2 }) },
        { path: "it is told one on the cell already was left where it is",
            does: () => {
                at.windows = root.open("STARTED");
                root.hearsAgo(5000);
            },
            meant: root.meant(["STARTED: heldBehind"], { ends: ["left"], due: 2 }) },
        { path: "his keys still, it is told that one was raised",
            does: () => {
                Sessions.keysInUse = false;
                root.hearsAgo(0);
            },
            meant: root.meant([], { raised: [50], ends: ["raised"], due: 2 }) },
        // One asked for a moment ago is coming still and none is asked
        // beside it, so what was asked before is forgotten first.
        { path: "with none open it is told one of its own was asked with the focus",
            does: () => {
                at.windows = [];
                Sessions.attaching = ({});
                root.hearsAgo(0);
            },
            meant: root.meant([], { ostioles: ["STARTED"], ends: ["own"], due: 2 }) },
        // Nothing told of his keys is not his keys still: read as still,
        // a shell just started, or one the word of them never reached,
        // raised every start over what he typed in.
        { path: "with nothing heard of his keys yet one is opened without the focus",
            does: () => {
                at.windows = root.open("");
                Sessions.attaching = ({});
                Sessions.keysTouch = { inUse: false, came: 0, went: 0 };
                root.hearsAgo(5000);
            },
            meant: root.meant(["STARTED: heldBehind"],
                { ostioles: ["STARTED, unfocused"], ends: ["behind"], due: 2 }) },
        // Held then too, a Go To pressed before the first word of his
        // keys never came forward. The press is laid ahead, where no key
        // can be since it: that nothing heard holds no raise by itself
        // is what the step shows, and the bound's edge is reads()'s.
        { path: "with nothing heard of his keys yet one shown ahead of its press is raised",
            does: () => {
                at.windows = root.open("STARTED");
                root.hearsAt(Date.now() + root.ahead);
            },
            meant: root.meant([], { raised: [50], ends: ["raised"], due: 2 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        // The key he pressed with, and the hand still on it, are the
        // press's own: read as since it, every start came up behind him.
        { path: "his keys in use from before a press laid ahead, one is raised",
            does: () => {
                at.windows = root.open("STARTED");
                Sessions.keysInUse = true;
                root.hearsAt(Date.now() + root.ahead);
            },
            meant: root.meant([], { raised: [50], ends: ["raised"], due: 2 }) },
        // His keys going still here are stamped by the clock, a second
        // back, and this step alone reads that stamp, against a press it
        // lays five seconds back in the same call, three and a half to
        // spare: the one step through the shell's own stamping of keys
        // gone still. No later step reads it, the keys put back after,
        // so one set between them later rides on no clock. Its press has a
        // name of its own, as the raise's below has: under the name the
        // steps above press by, its line was theirs word for word, and
        // neither could fail alone (a council, 2026-12-15).
        { path: "a key that came since the press holds the raise though his keys went still",
            does: () => {
                Sessions.keysInUse = false;
                root.hearsAt(Date.now() - 5000, "a press his keys went still after");
            },
            meant: root.meant(["STARTED: heldBehind"], { ends: ["left"], due: 2 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        // The figure is what the line is for, to tell a rule that read
        // his keys wrong: press and keys are both laid, so it is said
        // whole, and a raise told another time than its press's says
        // another. Its press has a name of its own: under the name the
        // steps above press by, its whole line met their wanted line's
        // start too, and that line could fail no more (a council,
        // 2026-12-15).
        { path: "a raise's line says how long before its press his keys went still",
            does: () => {
                const pressed = Date.now() - 5000;
                Sessions.keysTouch = { inUse: false, came: 1, went: pressed - 700 };
                root.hearsAt(pressed, "a press laid with its keys");
            },
            meant: root.meant([], { raised: [50], ends: ["raised"], due: 2 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        // The figures hold the rule; these two hold the press the shell
        // hands it, on no clock, since keys gone still are read against
        // the press alone: handed a press a second off either way, every
        // step above still passed (a council, 2026-12-15).
        { path: "keys gone still half a second past the press are the press's own: raised",
            does: () => {
                const pressed = Date.now() - 5000;
                Sessions.keysTouch = { inUse: false, came: 1, went: pressed + 500 };
                root.hearsAt(pressed, "a press with keys still at its edge");
            },
            meant: root.meant([], { raised: [50], ends: ["raised"], due: 2 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        { path: "gone still a millisecond later they are since it, and the raise is held",
            does: () => {
                const pressed = Date.now() - 5000;
                Sessions.keysTouch = { inUse: false, came: 1, went: pressed + 501 };
                root.hearsAt(pressed, "a press with keys still past its edge");
            },
            meant: root.meant(["STARTED: heldBehind"], { ends: ["left"], due: 2 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        // Those due are looked at as any of them moves, which here is
        // while the first press's folder is still looked for: the press
        // stands all the same, and the same start begins nothing.
        { path: "a start to orchestrate a quest is begun beside one on it, pressed twice",
            does: () => {
                Sessions.start("QEST-SPAR", root.folder, false, "Spar");
                root.aged(root.minted[5], 1000);
                Sessions.start("QEST-SPAR", root.folder, false, "Spar");
                Sessions.start("QEST-SPAR", root.folder, true, "Spar");
            },
            meant: root.meant(["Spar: heldAlready", "Spar: heldBegun", "Spar: heldBegun"],
                { started: 2, due: 4 }) },
        // Said never up, as it was across a sleep, his next press began
        // a second beside it.
        { path: "one whose pi says it runs long after the press is said up, and not shown",
            does: () => {
                root.aged(root.minted[8], root.longAgo);
                root.runs(root.minted[8], "SPARRED");
            },
            meant: root.meant(["Spar: heldUnseen", "Spar: heldUp"], { due: 3 }) },
        // A start's id is minted at the press and said in its pi's
        // words, where any program of his can read it: a session that
        // ran before the press and says that id came up as the one he
        // began. Told beside one that is his, so the step ends on that.
        // Begun a millisecond past the slack a start is read by: begun
        // in 1970, any slack up to years passed (a council, 2026-12-15).
        // His words to a new session mint an id the same way and are
        // held to the same rule, which one saying their id shows.
        { path: "one saying a start's id, or his words', that began before the press is not taken",
            does: () => node.tell({ changed: [root.told(root.minted[9], "FORGED",
                Sessions.rowsDue[root.minted[9]].at - 2001), root.told(root.minted[5], "MIMED",
                Sessions.rowsDue[root.minted[5]].at - 2001), root.told(root.minted[6], "OTHER")] }),
            meant: root.meant([], { raised: [51], due: 2, shown: ["OTHER window:9002"] }) },
        // On his own machine a pi's start is its presence's own word,
        // which any program of his writes: the hold a session sits in
        // is the node's, and the start answered which it began. His
        // words are held to that too, shown by one saying their id,
        // in a telling ahead of their own: told beside their own in
        // one, the shell wrote no line of it.
        { path: "one begun since the press that sits in another hold than its start's is not taken",
            does: () => {
                node.tell({ changed: [Object.assign(root.told(root.minted[9], "UNHELD",
                    Sessions.rowsDue[root.minted[9]].at), { held: "h-other" }),
                    Object.assign(root.told(root.minted[5], "UNWORDED",
                        Sessions.rowsDue[root.minted[5]].at), { held: "h-other" })] });
                node.tell({ changed: [root.told(root.minted[5], "WORDED")] });
            },
            meant: root.meant([], { raised: [51], due: 1, shown: ["WORDED window:9002"] }) },
        // A process's start is read off the second the machine booted,
        // so one begun at the press may read as up to a second before
        // it, and the slack the shell gives is twice that
        // (startReadWithin): at the whole of it the pi is taken still.
        { path: "its own pi, read as begun two seconds before the press, is shown as it runs",
            does: () => root.runs(root.minted[9], "SPARLED",
                Sessions.rowsDue[root.minted[9]].at - 2000),
            meant: root.meant([], { raised: [51], due: 0 }) },
        { path: "one more start is begun, which a host of pi's takes up",
            does: () => Sessions.start("QEST-HOST", root.folder, false, "Host"),
            meant: root.meant(["Host: heldBegun"], { started: 1, due: 1 }) },
        // A session a host runs never sits in its start's hold, its
        // process being the host's: it is listed in none, or in the
        // hold whose command joins it. Held to its start's, never shown.
        { path: "one a host runs, listed in the hold that joins it, is taken by when its pi began",
            does: () => {
                const one = root.told(root.minted[10], "HOSTED");
                one.presence.hosted = { openedAt: Sessions.rowsDue[root.minted[10]].at };
                one.held = "h-joins";
                node.tell({ changed: [one] });
            },
            meant: root.meant([], { raised: [51], due: 0 }) },
        { path: "one more start is begun, whose pi is a child of what its hold runs",
            does: () => Sessions.start("QEST-WRAP", root.folder, false, "Wrap"),
            meant: root.meant(["Wrap: heldBegun"], { started: 1, due: 1 }) },
        // The node finds a pi in the hold whose program it is. Where
        // that program stays and runs pi as its child, pi is listed in
        // no hold for good, whatever the machine names as its pi. His
        // keys are laid gone still at the edge of the press its start
        // made: handed a second early by its own road, it is not raised.
        { path: "one listed in no hold at all is taken by when its pi began",
            does: () => {
                const one = root.told(root.minted[11], "WRAPPED");
                delete one.held;
                Sessions.keysTouch = { inUse: false, came: 1,
                    went: Sessions.rowsDue[root.minted[11]].at + 500 };
                node.tell({ changed: [one] });
            },
            meant: root.meant([], { raised: [51], due: 0 }),
            after: () => {
                Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
            } },
        // A node waits up to a minute for room before it begins a
        // start, and a hold is listed only once it is begun: a first
        // whose start was unanswered read as held no more, another was
        // begun beside it and the first was begun later too, two
        // sessions for the one intent (a council, 2026-12-15).
        { path: "one more start is begun, its node slow to answer the start",
            does: () => {
                root.startsLater = true;
                root.yard();
            },
            meant: root.meant(["Yard: heldBegun"], { started: 1, due: 1 }) },
        // The shell ends an ask it has waited two looks on: stopped
        // here, so the start stays out for as long as the steps take,
        // on no clock. An ask made later starts those looks anew.
        { path: "it is said not shown yet, its start unanswered still",
            does: () => {
                Sessions.askTimer.stop();
                root.aged(root.minted[12], Sessions.startsWithin + root.short);
            },
            meant: root.meant(["Yard: heldUnseen"], { due: 1 }) },
        { path: "pressed then with no hold of it to list yet, the same start begins nothing",
            does: root.yard, meant: root.meant(["Yard: heldAlready"], { due: 1 }) },
        { path: "its start answered and nothing held for it, the same start begins another",
            does: () => {
                root.startsLater = false;
                root.startsOwed.forEach(answer => answer());
                root.startsOwed = [];
                root.yard();
            },
            meant: root.meant(["Yard: heldBegun"], { started: 1, due: 1 }) },
        // A listing's answer acted on the first as it stood when it was
        // asked. Shown meanwhile, its window is the press's answer:
        // another was begun beside the one on his screen.
        { path: "that one is shown while what is held is listed for a press of the same start",
            does: () => {
                root.aged(root.minted[13], Sessions.startsWithin + root.short);
                root.holdsLater = true;
                root.yard();
                root.runs(root.minted[13], "YARDED");
            },
            meant: root.meant(["Yard: heldUnseen", "Yard: heldCame"], { raised: [51], due: 0 }) },
        { path: "the listing answered then, nothing held, begins none beside the one shown",
            does: () => {
                root.holdsLater = false;
                root.holdsOwed.forEach(then => then(""));
                root.holdsOwed = [];
            },
            meant: root.meant([], {}) },
        { path: "the same start pressed once that one is shown begins another",
            does: root.yard, meant: root.meant(["Yard: heldBegun"], { started: 1, due: 1 }) },
        // Let go meanwhile, the foot says to start it again, and the
        // press that does begins one: the listing asked before then
        // answered for a first that is no more, and began one beside it.
        { path: "let go while what is held is listed, and pressed again, it is begun once",
            does: () => {
                root.aged(root.minted[14], Sessions.startsWithin + root.short);
                root.holdsLater = true;
                root.yard();
                Sessions.begunAt = Object.create(null);
                root.holdsLater = false;
                root.yard();
            },
            meant: root.meant(["Yard: heldUnseen", "Yard: heldLost", "Yard: heldBegun"],
                { started: 1, due: 1 }) },
        { path: "the listing asked before answers, nothing held: none is begun beside that one",
            does: () => {
                root.holdsOwed.forEach(then => then(""));
                root.holdsOwed = [];
            },
            meant: root.meant(["Yard: heldAlready"], { due: 1 }) },
        // A node that began none leaves the start to a holder of the
        // shell's own, and that is a begin landed too: held as still
        // out, each press of it was refused until it was let go.
        { path: "one more start is begun by a holder of the shell's own, its node beginning none",
            does: () => {
                root.startsSaid = JSON.stringify({ Err: "no room is kept here" });
                root.wharf();
            },
            meant: root.meant(["Wharf: heldBegun"], { started: 1, due: 2 }),
            after: () => {
                root.startsSaid = null;
            } },
        { path: "said not shown yet and pressed with nothing held, that start begins another",
            does: () => {
                root.aged(root.minted[16], Sessions.startsWithin + root.short);
                root.wharf();
            },
            meant: root.meant(["Wharf: heldUnseen", "Wharf: heldBegun"], { started: 1, due: 2 }) },
        // Let go with no press since, the foot says to start it again
        // and the press that asked is the one that did: a listing's
        // answer that began nothing then left that press doing nothing.
        { path: "that one is let go while what is held is listed for a press of the same start",
            does: () => {
                root.aged(root.minted[17], Sessions.startsWithin + root.short);
                root.holdsLater = true;
                root.wharf();
                const kept = Object.assign(Object.create(null), Sessions.begunAt);
                delete kept[root.minted[17]];
                Sessions.begunAt = kept;
            },
            meant: root.meant(["Wharf: heldUnseen", "Wharf: heldLost"], { due: 1 }) },
        { path: "the listing answered then, nothing held, begins it for the press that asked",
            does: () => {
                root.holdsLater = false;
                root.holdsOwed.forEach(then => then(""));
                root.holdsOwed = [];
            },
            meant: root.meant(["Wharf: heldBegun"], { started: 1, due: 2 }) }
    ]
    property int step: -1

    // A press at 5,000 ms looked at from 9,000 ms: a stretch of use that
    // ended as the press's key was let go is the press's own.
    function reads() {
        Expect.same("a key came since a press only past the letting go of the press's own",
            [{ inUse: false, came: 4000, went: 5400 }, { inUse: false, came: 5200, went: 5600 },
                { inUse: true, came: 5600, went: 0 }, { inUse: true, came: 4000, went: 0 }]
                .map(touch => Ostioles.touchedSince(touch, 5000, 9000)),
            [false, true, true, true]);
        Expect.same("a stretch of use begun well past a press is since it, not having outlasted it",
            Ostioles.touchedSince({ inUse: true, came: 5800, went: 0 }, 5000, 6300), true);
        Expect.same("keys in use from the press on are since it once they have outlasted it",
            [6500, 6501].map(now => Ostioles.touchedSince({ inUse: true, came: 4900, went: 0 },
                5000, now)), [false, true]);
        Expect.same("nothing heard of his keys reads as keys in use since before the press",
            [6500, 6501].map(now => Ostioles.touchedSince({ inUse: false, came: 0, went: 0 },
                5000, now)), [false, true]);
        Expect.same("keys gone still are since a press past half a second after it, no sooner",
            [5500, 5501].map(went => Ostioles.touchedSince({ inUse: false, came: 4000, went },
                5000, 9000)), [false, true]);
        Expect.same("a stretch of use begun since a press is since it past half a second after",
            [5500, 5501].map(came => Ostioles.touchedSince({ inUse: true, came, went: 0 },
                5000, 6000)), [false, true]);
        Expect.same("a raise's line says the word of his keys it went by, beside its press",
            [{ inUse: false, came: 4000, went: 4500 }, { inUse: true, came: 5800, went: 4500 },
                { inUse: true, came: 4000, went: 0 }, { inUse: false, came: 0, went: 0 }]
                .map(touch => Ostioles.touchSaid(touch, 5000, 9000)),
            ["his keys still since 500 ms before the press",
                "his keys in use since 800 ms after the press",
                "his keys in use since 1000 ms before the press",
                "nothing heard of his keys, 4000 ms after the press"]);
        Expect.same("a stretch of use is told by when it began, and ended a second before said",
            [Ostioles.touched({ inUse: false, came: 1, went: 2 }, true, 7000),
                Ostioles.touched({ inUse: true, came: 7000, went: 2 }, false, 9000)],
            [{ inUse: true, came: 7000, went: 2 }, { inUse: false, came: 7000, went: 8000 }]);
    }

    function next() {
        step += 1;
        from = { foot: footed.length, spawns: Niri.spawns.length, acts: Niri.acts.length,
            asked: nodeAsked.length, ends: ends.length, shows: at.shows.length };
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
                root.realAsks = Sessions.asksNode;
                Sessions.asksNode = (command, then) => {
                    root.nodeAsked = root.nodeAsked.concat([command.join(" ")]);
                    const holds = command.includes("holds");
                    if (holds && root.holdsLater) {
                        root.holdsOwed = root.holdsOwed.concat([then]);
                        return;
                    }
                    if (command.includes("start") && root.startsLater) {
                        root.startsOwed = root.startsOwed.concat([
                            () => then(GoToCases.startTook(command))]);
                        return;
                    }
                    then(command.includes("start") ? root.startsSaid ?? GoToCases.startTook(command)
                        : holds ? root.holdsSaid : "", holds ? root.holdsEnded : 0);
                };
                GoToCases.desk(Sessions, Niri, [[50, 500, 5], [51, 600, 9]]);
                at.windows = root.open("");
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
                reads();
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
