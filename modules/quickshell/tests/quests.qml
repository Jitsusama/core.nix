pragma ComponentBehavior: Bound
// Drives the launcher's quests (modules/quickshell/launcher/Quests.qml)
// through Quickshell itself, its rows made by the quests daemon
// (modules/quests) from a stand-in for the realm's node serving the
// harness's two lists, the open quests and the ended ones, and the
// sessions, as mycelium's does (its PROTOCOL.md, The Daemon Interface),
// with niri, pi's sessions and the launcher stood in. With nothing typed it
// lists the open quests, the one driving first, each saying its kind, as
// the harness says it past the node's own, and priority, the open ones
// the only ones its watch serves; typing finds an ended one too, asked of
// the daemon, which sends its row with its answer, after the open ones
// that match as well, and by its id, its summary and acts as an open one's;
// a daemon held as one that can't search leaves the open ones matched
// here, and is asked again by the listing a minute on;
// Return opens pi on a quest in the folder its record says, autoloaded,
// unless a session has it loaded, when it goes to that session's window;
// the right arrow steps into its facts, its parent's title among them,
// and y takes its id without making them; Start a Session there steps
// into the machines the realm's node places on, where it has more than
// this one, each that can't take a session dimmed with why, each other
// saying how it stands as Machines says it, from the node's machine
// records, and Wherever It Fits last; a row told while the launcher is
// open in another place is made ahead, after a frame, and drawn as it is
// now on the step back, which makes no row, though none is made ahead as
// an opening fills in at home, holds another place's step or wakes its
// sources, or under a viewer's command line; shut, the rows owed are made
// after a while, a turn's worth at a time, and none once it's open; rows
// owed past a turn's worth are made a turn's worth a frame, felt as the
// place's ahead, one that throws let go for its step back and the rest
// made still, and none as a close runs a batch waiting on its frame,
// though the rows' drawn hasn't yet followed it; and a quest made since is heard,
// shut making no row, the daemon telling only the rows that moved, so a
// list written again with only when each was heard moved tells none and
// every other row is kept. It exits 0 once every case holds, and
// otherwise 1, saying which didn't. Long because each case follows the
// last on one daemon, its stand-in node and the launcher's held steps, so
// a row made ahead is told by the same records the list was first made
// from, which a split would have to serve again in each half.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "launcher/RowsTold.js" as RowsTold
import "launcher/Thrown.js" as Thrown

ShellRoot {
    id: root

    readonly property string here: Quickshell.env("PWD")
    property string waiting: "the first reading"
    // The rows before the store is written again, and how many were made.
    property var made: []
    property int counted: 0
    // The keys the daemon told moved or gone since a case began.
    property var told: []
    // A case waiting on the daemon's answer to what it typed, and what it
    // does with the rows found.
    property var pending: null

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    // How many rows were made since a case counted them, and which.
    function rowsSince() {
        return `${theQuests.tally.rows - root.counted} rows: ${theQuests.tally.lately.join(", ")}`;
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    QtObject {
        id: theLauncher

        property bool open: false
        // Whether it wants the quests' rows (Wanted.js), as it doesn't
        // while it's shut, which a case turns.
        property bool wanting: true
        function wants(source) {
            return wanting;
        }
        // The steps held, one in another place once a case steps there,
        // and whether the command line is over a viewer's.
        property var held: []
        property bool viewing: false
        // Whether it's opening or waking an opening's sources, as a chord's
        // and a kept opening's place is as it holds its step.
        property bool opening: false
        property bool waking: false
        // What waits for its next frame, run a frame's time later while
        // open or opening, and at once while shut, as no frame is coming,
        // as Launcher.qml's afterFrame does. A case holds the frames to
        // draw each itself.
        property var framed: []
        property bool framesHeld: false
        function afterFrame(then) {
            if (!open && !opening) {
                then();
                return;
            }
            framed = framed.concat([then]);
            if (!framesHeld)
                frameDrawn.restart();
        }
        function drawFrame() {
            const due = framed;
            framed = [];
            Thrown.runEach(due, said => console.warn(`what waited on a frame threw: ${said}`));
        }
        // Shut, or an opening ended unopened, what waits on a frame runs
        // in that turn, as Launcher.qml's afterFramesDue does from its close
        // and its unopened, before what follows open need have.
        onOpenChanged: {
            if (!open)
                drawFrame();
        }
        onOpeningChanged: {
            if (!opening && !open)
                drawFrame();
        }
        // What work it felt, by name, as Launcher.qml's feltSpan hears it.
        readonly property bool spansHeard: true
        property var felt: []
        function feltSpan(name, from) {
            felt = felt.concat([name]);
        }
        // The orchestrators the harness lists, as the launcher's sources
        // hold them, which a case fills.
        property var sources: []
    }

    Timer {
        id: frameDrawn

        interval: 16
        onTriggered: theLauncher.drawFrame()
    }

    // A moment for what's told to settle, then the next step, and the step
    // waiting on the quest's row of the session told next.
    Timer {
        id: settle

        property var then: null
        interval: 200
        onTriggered: then()
    }
    function settleThen(then) {
        settle.then = then;
        settle.restart();
    }
    property var toldWaits: null
    // The row whose telling it waits on.
    property string toldFor: "row:quests:QEST-20261003-PROMPT"

    Launcher.Quests {
        id: theQuests

        launcher: theLauncher
        settings: ({ name: "quests" })
        onAllChanged: {
            root.read();
            if (root.waiting === "the quest made since" && theQuests.all.length > 3)
                Qt.callLater(root.since);
        }
    }

    // Each time Quests tells the launcher its rows changed, counted for
    // the cases that hold a row told is said and one untold isn't, and how
    // many rows' lines it had worked out before a case's step.
    property int changes: 0
    property int changesBefore: 0
    property int linesBefore: 0
    // What the last telling said moved, and whether it was out of sight.
    property var lastChange: null
    // How many turns of the rows made shut left more owed. From the first,
    // their while is an hour again, so the rest can only go a turn on.
    property int shutTurnsOn: 0
    Connections {
        target: theQuests.served

        function onAheadShutMoreChanged() {
            if (!theQuests.served.aheadShutMore)
                return;
            root.shutTurnsOn += 1;
            theQuests.served.aheadShutAfter = 3600000;
        }

        function onAheadShutWaitingChanged() {
            if (!theQuests.served.aheadShutWaiting)
                Qt.callLater(root.shutRested);
        }
    }
    // The step waiting on the clock of the rows made shut coming to rest,
    // run a turn after it stops with none started in its place, so the
    // case waits on the clock itself and on no time of its own.
    property var shutRests: null
    function shutRested() {
        if (theQuests.served.aheadShutWaiting || root.shutRests === null)
            return;
        const then = root.shutRests;
        root.shutRests = null;
        then();
    }
    Connections {
        target: theQuests

        function onChanged() {
            root.changes += 1;
            root.lastChange = [theQuests.changedWhy, theQuests.changedUnseen];
        }
    }

    // Each change the daemon tells, after the quests took it, its keys
    // kept for the case that waits on it.
    Connections {
        target: theQuests.served

        function onHeard(changed, gone) {
            for (let at = 0; at < changed.length; at += 1)
                root.told.push(changed[at]);
            for (let at = 0; at < gone.length; at += 1)
                root.told.push(gone[at]);
            root.read();
            const rows = () => theQuests.looksThrough();
            if (root.waiting === "its session heard"
                && rows().some(row => row.side.endsWith("WCJQSG")))
                Qt.callLater(root.sessionHeard);
            if (root.waiting === "told away"
                && root.told.includes("row:quests:QEST-20261003-PROMPT") && !settled.running)
                settled.start();
            if (root.toldWaits !== null && root.told.includes(root.toldFor)) {
                const then = root.toldWaits;
                root.toldWaits = null;
                root.settleThen(then);
            }
            if (root.waiting === "heard shut" && theQuests.counted() === "4 open, 1 apical")
                Qt.callLater(root.heardShut);
            if (root.waiting === "only those heard"
                && !rows().some(row => row.key === "quest:QEST-20261020-NEWONE")
                && theQuests.counted() === "3 open, 1 apical")
                Qt.callLater(root.onlyThoseHeard);
        }

        // The answer a case waits on, taken as Quests takes it.
        function onSearched(words) {
            const pending = root.pending;
            if (pending === null || pending.words !== words)
                return;
            root.pending = null;
            Qt.callLater(() => {
                try {
                    pending.then(theQuests.search(words).rows);
                } catch (error) {
                    root.fail(error.message);
                }
            });
        }
    }

    // The case waiting on an answer said as dropped, and what it does then.
    property var whenDropped: null
    // Each answer Quests said was dropped, as it said it came, in order.
    property var dropped: []
    // How many asks Quests said its daemon left unanswered.
    property int leftSaid: 0
    // How many answers Quests said found more.
    property int saidFound: 0
    Connections {
        target: theQuests

        function onFoundMore() {
            root.saidFound += 1;
        }

        function onLeftUnanswered() {
            root.leftSaid += 1;
        }

        function onAnswerDropped(came) {
            root.dropped = root.dropped.concat([came]);
            const then = root.whenDropped;
            // Read once nothing is asked still, so one said by an answer to words typed
            // over, the ask after it yet to be answered, is counted too.
            if (then === null || theQuests.served.asking !== "")
                return;
            root.whenDropped = null;
            try {
                then(came);
            } catch (error) {
                root.fail(error.message);
            }
        }
    }

    // What `words` finds, once the daemon has answered it.
    function whenFound(words, then) {
        root.pending = { words: words, then: then };
        theQuests.search(words);
    }

    // What `words` finds once it finds anything, asked again a moment later
    // while the daemon finds nothing, as it does until it has heard what a
    // case told the node.
    function onceFound(words, then) {
        whenFound(words, rows => {
            if (rows.length > 0) {
                then(rows);
                return;
            }
            theQuests.served.ended();
            again.words = words;
            again.then = then;
            again.start();
        });
    }
    Timer {
        id: again

        property string words: ""
        property var then: null
        interval: 25
        onTriggered: root.onceFound(words, then)
    }

    // The first cases wait for the quests' rows and their count, and the
    // machines, in whichever order they come. They wait for the ended
    // quests too, which the daemon hears on a follow of their own: the
    // laptop's row counts its ended part only once that one has answered,
    // and a case read a beat before it found none (18 December).
    readonly property bool machinesHeard: theQuests.machineKind?.answered ?? false
    onMachinesHeardChanged: read()
    readonly property string laptopRow: "row:quests:QEST-20261001-LAPTOP"
    function endedHeard() {
        return theQuests.served.held[laptopRow]?.row?.held?.parts?.ended === 1;
    }
    function read() {
        if (root.waiting === "the first reading" && theQuests.all.length === 3 && machinesHeard
            && endedHeard() && theQuests.counted() === "3 open, 1 apical")
            Qt.callLater(root.first);
    }

    // A quest as the harness lists it, and as the node serves it: under
    // the node's kind, with the quest's own again as quest.kind.
    function quest(id, title, served, fields) {
        return Object.assign({
            key: `${served}:${id}`, kind: served, heard: 1, id: id, title: title,
            "quest.kind": "quest", summary: `What ${title} is about.`, start: root.here
        }, fields);
    }
    readonly property var open: [
        quest("QEST-20261001-LAPTOP", "Bootstrap the laptop", "quest", { status: "active",
            priority: "driving", rank: 1, updated: "2026-10-22", start: `${root.here}/newer`,
            changes: { proposed: 4, onMain: 3, reached: 1, notReached: 2, notKnown: 0 } }),
        quest("QEST-20261003-PROMPT", "Retune the prompt", "quest", {
            "quest.kind": "subquest", parent: "QEST-20261001-LAPTOP", status: "active",
            priority: "queued", rank: 2, updated: "2026-10-21T09:00:00.000Z",
            start: `${root.here}/session` }),
        quest("QEST-20261004-STICK", "Wait on the stick", "quest", { status: "blocked",
            priority: "bench", rank: 1, updated: "2026-10-04" })
    ]
    readonly property var ended: [
        quest("QEST-20250105-BANNER", "Tune the banner", "ended-quest", { status: "concluded",
            updated: "2025-01-05" }),
        // A part of the laptop's that ended, which its row counts and no
        // search of the cases here finds.
        quest("QEST-20250901-SPARES", "Dock a spare", "ended-quest", {
            "quest.kind": "subquest", parent: "QEST-20261001-LAPTOP", status: "concluded",
            updated: "2025-09-01" })
    ]

    // The realm's machines as the node lists them: this one, one out of
    // reach, one ready on its battery and a room, which the node reached
    // as a worker.
    readonly property var machines: [
        { key: "machine:alpha", name: "alpha", here: true, state: "ready" },
        { key: "machine:beta", name: "beta", state: "unreachable",
            measured_at: "2026-11-08T05:20:00Z" },
        { key: "machine:gamma", name: "gamma", state: "ready",
            power: { on_battery: true, charge: 40 } },
        { key: "machine:delta", name: "delta", state: "ready", worker: true }
    ]

    // The node's watch of each kind, by kind, so the node can tell it more,
    // and what it was to be told of a kind it hasn't watched yet, told once
    // it does: the quests daemon watches each kind in its own time, so a
    // case reached before its session watch would otherwise tell nobody.
    property var watches: ({})
    property var untold: ({})

    function tell(kind, change) {
        const watch = root.watches[kind];
        if (!watch) {
            root.untold[kind] = (root.untold[kind] ?? []).concat([change]);
            return;
        }
        watch.socket.write(`${JSON.stringify(Object.assign({ id: watch.id }, change))}\n`);
        watch.socket.flush();
    }

    // What was held for a kind until its watch, told after its answer.
    function toldLate(kind) {
        const held = root.untold[kind] ?? [];
        delete root.untold[kind];
        for (const change of held)
            tell(kind, change);
    }

    // A stand-in for the machine's node, speaking the daemon interface:
    // hello, and a watch of either list or the sessions, which the quests
    // daemon makes the rows from, or of the machines, which the shell
    // reads, each answered whole.
    SocketServer {
        active: true
        path: Sessions.nodePath
        handler: Socket {
            id: asked
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const lists = { quest: root.open, "ended-quest": root.ended, session: [] };
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    } else if (ask.ask === "watch" && ask.kind === "machine") {
                        answer = { id: ask.id, records: root.machines };
                    } else if (ask.ask === "watch" && ask.kind in lists) {
                        root.watches[ask.kind] = { socket: asked, id: ask.id };
                        answer = { id: ask.id, records: lists[ask.kind] };
                    } else {
                        root.fail(`an ask the quests have no need of: ${line}`);
                        answer = { id: ask.id, error: { code: "unknown-ask", message: line } };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                    if (ask.ask === "watch")
                        root.toldLate(ask.kind);
                }
            }
        }
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: root.fail(`never came: ${root.waiting}, said dropped `
            + JSON.stringify(root.dropped))
    }

    function names(rows) {
        return rows.map(row => row.name).join(", ");
    }

    function first() {
        if (root.waiting !== "the first reading")
            return;
        root.waiting = "the first cases";
        // The rows owed are made shut only once a case says, each case
        // before it counting on none being.
        theQuests.served.aheadShutAfter = 3600000;
        try {
            const open = theQuests.everything();
            expect("the open quests, driving first",
                names(open) === "Bootstrap the laptop, Retune the prompt, Wait on the stick", names(open));
            const [laptop, prompt, stick] = open;
            expect("a quest says its priority", laptop.side === "apical", laptop.side);
            expect("a subquest says its kind too", prompt.side === "ramus \u00b7 primordial", prompt.side);
            expect("a blocked one wears waiting's mark", stick.glyph === Theme.glyph.pending, stick.glyph);
            expect("an active one wears its own", laptop.glyph === Theme.glyph.active, laptop.glyph);
            expect("one reads its summary, how far its changes came, then its parts",
                laptop.reads === "What Bootstrap the laptop is about. "
                    + "Changes: 3 of 4 merged, 2 not on your machines yet. "
                    + "Parts: 1 open, 1 ended.", laptop.reads);
            // Its parts are rows of their own one step in, after what's said
            // of itself: the ramus under it, as Hyphae lists that one.
            const within = laptop.verbs();
            expect("stepping in lists its changes, its parts and how many ended", names(within)
                === "Start Here, ID, Status, Changes, Retune the prompt, Parts Ended, "
                    + "Last Touched, Folder", names(within));
            expect("its changes say how many are merged and how many aren't on his machines",
                within[3].side === "3 of 4 merged, 2 not on your machines yet", within[3].side);
            expect("and the parts that ended are counted", within[5].side === "1", within[5].side);
            const part = within[4];
            expect("a part is the hypha its own row is and steps into its own facts",
                part.side === prompt.side && part.key === prompt.key
                && names(part.verbs()).startsWith("Start Here, ID"), `${part.side} ${part.key}`);
            expect("one with no session is its own", laptop.is === "quest:QEST-20261001-LAPTOP",
                laptop.is);
            expect("only the open ones served", theQuests.looksThrough().length === 3
                && !("row:quests:QEST-20250105-BANNER" in theQuests.served.held),
                names(theQuests.looksThrough()));
            expect("a search waits on the daemon", theQuests.awaits("banner"), "it doesn't");
            // The daemon hears the ended quests on a follow of their own, so
            // on a loaded builder the first search may come before them.
            onceFound("banner", banner => {
                expect("a finished one, found by typing",
                    names(banner) === "Tune the banner" && banner[0].glyph === Theme.glyph.done
                        && banner[0].side === "5 Jan 2025", `${names(banner)} ${banner[0]?.side}`);
                expect("and read as an open one is",
                    banner[0].reads === "What Tune the banner is about.", banner[0].reads);
                expect("its acts an open one's", names(banner[0].verbs()).startsWith(
                    "Start Here, ID, Status, Last Touched, Folder"),
                    names(banner[0].verbs()));
                expect("answered, a search waits no more", !theQuests.awaits("banner"),
                    "it waits");
                // Stepped into from home, Quests holds the one found, so
                // it's selected there; closing lets it go.
                expect("held in Quests while it's found", names(theQuests.everything())
                    === "Bootstrap the laptop, Retune the prompt, Wait on the stick"
                        + ", Tune the banner",
                    names(theQuests.everything()));
                theLauncher.open = true;
                theLauncher.open = false;
                expect("let go as the launcher closes", theQuests.everything().length === 3,
                    names(theQuests.everything()));
                expect("an open one titled as its row says",
                    theQuests.titleOf("QEST-20261001-LAPTOP") === "Bootstrap the laptop",
                    theQuests.titleOf("QEST-20261001-LAPTOP"));
                // Named by its id, as Machine's disk names what fills it,
                // a finished one's title is asked of the daemon.
                expect("a finished one's title asked, not known yet",
                    theQuests.titleOf("QEST-20250105-BANNER") === undefined,
                    theQuests.titleOf("QEST-20250105-BANNER"));
                root.waiting = "a finished one's title";
                root.whenTitled = () => {
                    expect("a finished one titled as the daemon answers",
                        theQuests.titleOf("QEST-20250105-BANNER") === "Tune the banner",
                        theQuests.titleOf("QEST-20250105-BANNER"));
                    root.waiting = "the first cases";
                    root.searchedThe(laptop, prompt);
                };
            });
        } catch (error) {
            fail(error.message);
        }
    }

    // A case waiting on the titles the daemon answers.
    property var whenTitled: null
    Connections {
        target: theQuests

        function onTitlesHeard() {
            const then = root.whenTitled;
            root.whenTitled = null;
            if (then)
                Qt.callLater(() => {
                    try {
                        then();
                    } catch (error) {
                        root.fail(error.message);
                    }
                });
        }
    }

    // What "the" and an id find.
    function searchedThe(laptop, prompt) {
        try {
            // Each matches "the" as well, and the finished one is the
            // shortest, yet the open ones come first.
            whenFound("the", the => {
                expect("the open ones before the finished one",
                    the.length === 4 && names(the).endsWith(", Tune the banner"), names(the));
                whenFound("20261003", byId => {
                    expect("found by its id", names(byId) === "Retune the prompt", names(byId));
                    // Typed back to the words answered, the ask for the
                    // letter taken off is let go: its answer is searched
                    // again for by nothing, so Quests says it was dropped,
                    // or a key listed without it waited on it for good.
                    // Two letters are taken off, each asked in its turn, so the
                    // first's answer is to words typed over: it says nothing, the
                    // answer to what was asked after still to come, or it ended a
                    // later key's mark with that key's own answer yet to come.
                    expect("words not answered wait on the daemon",
                        theQuests.awaits("2026100"), "they don't");
                    expect("and so do words typed over them, asked in their turn",
                        theQuests.awaits("202610") && theQuests.served.asking === "202610",
                        theQuests.served.asking);
                    expect("typed back to the words answered, nothing waits",
                        !theQuests.awaits("20261003"), "it waits");
                    root.dropped = [];
                    // Named, with what was said dropped, so a drop said only while an ask
                    // stands, or never, fails by what it waited on.
                    root.waiting = "an answer said as dropped";
                    root.whenDropped = came => {
                        root.waiting = "the first cases";
                        expect("of two answers typed back from, only the last says it was dropped",
                            JSON.stringify(root.dropped) === "[true]",
                            JSON.stringify(root.dropped));
                        // An ask the daemon went from, which the rows say (documents.qml
                        // holds when), is passed on, so a key held for Quests or listed
                        // without it waits on it no longer. The daemon here is the real
                        // one and stays, so the rows' word is said for it.
                        const leftBefore = root.leftSaid;
                        theQuests.served.leftUnanswered();
                        expect("an ask the rows say was left unanswered is passed on",
                            root.leftSaid === leftBefore + 1, root.leftSaid - leftBefore);
                        root.listedOverAnAsk(laptop, prompt);
                    };
                });
            });
        } catch (error) {
            fail(error.message);
        }
    }

    // The words a listing gives are the ones wanted from then, whether it asks or lists
    // an answer held, and with no `awaits` before it, as Return's listing inside a key's
    // turn has none. The launcher lists nothing but a held key's own words while one is
    // held (awaited.qml holds that), so a listing's words are never ones typed over.
    // Each is read by what Quests then says of an answer, found or dropped, since that
    // is all the words searched last decide.
    function listedOverAnAsk(laptop, prompt) {
        const foundBefore = root.saidFound;
        const droppedBefore = root.dropped.length;
        expect("words not answered wait on the daemon", theQuests.awaits("retune"),
            "they don't");
        // Typed back to words answered and listed with nothing weighed: the ask typed
        // over is wanted no longer, so its answer is said as dropped. Left as the words
        // wanted, it was said as found, and what's typed was listed once more for
        // nothing (a council, 2026-12-09).
        const back = names(theQuests.search("20261003").rows);
        root.waiting = "an answer to words typed back from";
        root.pending = { words: "retune", then: () => {
            expect("answered words listed over an ask leave that ask's answer said as dropped",
                back === "Retune the prompt" && root.saidFound === foundBefore
                    && JSON.stringify(root.dropped.slice(droppedBefore)) === "[true]",
                JSON.stringify([back, root.saidFound - foundBefore,
                    root.dropped.slice(droppedBefore)]));
            // A listing that asks, with nothing weighed before it, wants its own answer:
            // said as found, so what's typed is listed again with it. With the words left
            // where they were it was said as dropped and never listed.
            theQuests.search("laptop");
            root.waiting = "an answer to words a listing asked";
            root.pending = { words: "laptop", then: () => {
                root.waiting = "the first cases";
                expect("a listing that asks with nothing weighed has its answer said as found",
                    root.saidFound === foundBefore + 1
                        && root.dropped.length === droppedBefore + 1,
                    JSON.stringify([root.saidFound - foundBefore,
                        root.dropped.slice(droppedBefore)]));
                root.refuserAskedAgain(laptop, prompt);
            } };
        } };
    }

    // A daemon that can't search leaves the open quests matched here, and is searched
    // all the same, the rows deciding whether that asks it: inside the minute a refusal
    // leaves it unasked nothing is, and past it the listing asks. Turned away by its
    // refusal alone, it was asked again by nothing but a hello, however long ago it
    // refused (a council, 2026-12-09). The daemon here is the real one and searches, so
    // the rows are told it refused, as documents.qml holds one that does is taken. The
    // search is ended first, as a closing ends it, so no answer held is listed instead.
    function refuserAskedAgain(laptop, prompt) {
        const rows = theQuests.served;
        const open = found => found.length === 3 && found.every(row => row.unfinished);
        rows.ended();
        rows.searchless = true;
        rows.searchlessAt = Date.now();
        rows.searchlessFrom = Date.now() - 42000;
        const askedFrom = rows.link.asked;
        const here = theQuests.search("the").rows;
        expect("a daemon that can't search leaves the open ones matched here, unasked",
            open(here) && rows.link.asked === askedFrom && theQuests.heading !== "",
            JSON.stringify([names(here), rows.link.asked - askedFrom, theQuests.heading]));
        rows.searchlessAt = Date.now() - rows.searchlessFor - 1;
        root.waiting = "a refusing daemon's answer a minute on";
        root.pending = { words: "the", then: found => {
            root.waiting = "the first cases";
            expect("and its answer ends the refusing, the ended ones found again",
                found.length === 4 && names(found).endsWith(", Tune the banner")
                    && !rows.searchless && theQuests.heading === "",
                JSON.stringify([names(found), rows.searchless, theQuests.heading]));
            root.leftHoldsNoKey(laptop, prompt);
        } };
        const meanwhile = theQuests.search("the").rows;
        expect("a minute on it's asked by the listing, the open ones matched here meanwhile",
            open(meanwhile) && rows.link.asked === askedFrom + 1,
            JSON.stringify([names(meanwhile), rows.link.asked - askedFrom]));
    }

    // A key is held, and a terminal's find told an answer is coming, only while one is:
    // an ask made again past its bound that goes unanswered too is left a minute
    // (documents.qml holds when), and no answer to it is on its way. Read as asked
    // still, every key typed back to its words was held for one, and a find waited on
    // it (a council, 2026-12-09). The daemon here answers, so each ask is aged past its
    // bound before its answer can land, and the search is ended after, as a closing ends
    // it, so neither answer is taken under the cases that follow.
    function leftHoldsNoKey(laptop, prompt) {
        const rows = theQuests.served;
        const askedFrom = rows.link.asked;
        const held = [theQuests.awaits("stick")];
        rows.onTheirWay.get("stick").at -= rows.onTheirWayFor;
        held.push(theQuests.awaits("stick"));
        const coming = theQuests.findingStill("");
        rows.onTheirWay.get("stick").at -= rows.onTheirWayFor;
        held.push(theQuests.awaits("stick"));
        expect("a key is held for words asked, and asked again past their bound, and for "
            + "none once that ask is left, which a find is told isn't coming",
            JSON.stringify(held) === "[true,true,false]" && coming === true
                && theQuests.findingStill("") === false && rows.link.asked === askedFrom + 2,
            JSON.stringify([held, coming, theQuests.findingStill(""),
                rows.link.asked - askedFrom]));
        rows.ended();
        root.droppedByThen = root.dropped.length;
        root.acts(laptop, prompt);
    }

    // With two realms linked each row that starts a session says first the
    // realm it starts in, as Sessions gives it to draw, and hands the start
    // what it showed as his Return took it, by which the start says he
    // chose that realm (Sessions.qml's chose). A machine that can't take
    // one starts none and draws none, and the quest's own row, its words
    // the daemon's, hands none. With one linked, as the cases around this
    // one stand, no note changes.
    function realmsDrawn(prompt) {
        Sessions.drawn = "harbour";
        const start = prompt.verbs()[0];
        const [here, away, other, , , anywhere] = start.verbs();
        const notes = [start, here, away, other, anywhere].map(row => row.note).join(" | ");
        expect("with two realms linked Start Here, each machine that can take a session and"
            + " Wherever It Fits say the realm first, and one that can't says none",
            notes === "harbour \u00b7 this machine | harbour \u00b7 this machine | out of reach | "
            + "harbour \u00b7 ready \u00b7 on battery 40% | harbour \u00b7 on alpha", notes);
        const press = { noted: "harbour \u00b7 this machine" };
        const handed = [start, here, other, anywhere, prompt].map(row => {
            Sessions.pressed = null;
            row.run(press);
            return Sessions.pressed === press;
        });
        expect("Start Here, a machine and Wherever It Fits each hand the start the press they"
            + " were run with, and the quest's own row hands none",
            handed.join() === "true,true,true,true,false", handed.join());
        Sessions.places = [];
        const alone = prompt.verbs()[0];
        expect("with this machine alone Start Here says the realm alone",
            alone.note === "harbour" && alone.verbs === null, alone.note);
        Sessions.drawn = "";
    }

    // How many answers Quests had said dropped once the cases above had read theirs.
    property int droppedByThen: 0

    // What Return and the right arrow do on an open quest.
    function acts(laptop, prompt) {
        try {
            laptop.run();
            expect("starting a session in its newest tree",
                JSON.stringify(Sessions.started)
                    === JSON.stringify(["QEST-20261001-LAPTOP", `${root.here}/newer`]),
                JSON.stringify(Sessions.started));
            prompt.run();
            expect("starting one where its newest session ran",
                JSON.stringify(Sessions.started)
                    === JSON.stringify(["QEST-20261003-PROMPT", `${root.here}/session`]),
                JSON.stringify(Sessions.started));

            // A day this year goes without its year.
            const touched = new Date().getFullYear() === 2026 ? "21 Oct" : "21 Oct 2026";
            const facts = prompt.verbs();
            // Each fact named first, as every part is, then what it says.
            expect("stepping in", names(facts)
                === "Start Here, ID, Status, Last Touched, Part Of, Folder",
                names(facts));
            // Return says the act that leads, so stepping in never lifts a
            // second one before it (Catalogue.js's leading).
            expect("Return says Start Here's verb", prompt.verb === facts[0].verb,
                `${prompt.verb} and ${facts[0].verb}`);
            // The doors into Agents, stood in to say what a quest hands them
            // for Its Cell: one with no session hands no address, so the
            // doors make no act of it.
            const handed = [];
            theLauncher.sources = [{ settings: { name: "doors" },
                withCell: (acts, address, name, verb) => {
                    handed.push([address ?? null, name, verb ?? null]);
                    return acts;
                } }];
            prompt.verbs();
            expect("a quest with no session hands the doors no address for Its Cell",
                JSON.stringify(handed) === JSON.stringify([[null, "Retune the prompt", null]]),
                JSON.stringify(handed));
            theLauncher.sources = [];
            const sides = facts.slice(1).map(row => row.side).join(", ");
            expect("what each says", sides
                === `QEST-20261003-PROMPT, growing \u00b7 primordial, ${touched}, `
                + "Bootstrap the laptop, ~/session", sides);
            const folder = facts[facts.length - 1];
            expect("its folder copied whole", folder.copy === `${root.here}/session`, folder.copy);
            expect("a fact copies itself", facts[1].verb === "copy", facts[1].verb);
            // What y takes is what its first fact copies, made without its
            // facts, since y over hundreds asks every row.
            const taken = typeof prompt.operands === "function" ? prompt.operands() : [];
            expect("y takes its id, as its first fact copies it", taken.length === 1
                && taken[0].verb === "copy" && taken[0].copies === facts[1].copies(),
                JSON.stringify(taken.map(one => one.copies)));
            expect("with this machine alone, Start Here holds no step",
                facts[0].verbs === null && facts[0].note === "", facts[0].note);
            expect("the node asked where sessions may go", Sessions.lookedAround > 0,
                Sessions.lookedAround);
            expect("a quest's title found by its id",
                theQuests.titleOf("QEST-20261004-STICK") === "Wait on the stick",
                theQuests.titleOf("QEST-20261004-STICK"));

            // With another machine the realm links, out of reach now.
            Sessions.places = [
                { name: "alpha", cannot: "", rather: "" },
                { name: "beta", cannot: "out of reach", rather: "" },
                { name: "gamma", cannot: "", rather: "" },
                { name: "delta", cannot: "", rather: "" },
                { name: "epsilon", cannot: "", rather: "" }
            ];
            Sessions.fits = "alpha";
            const start = prompt.verbs()[0];
            expect("Start Here says where Return starts one", start.note === "this machine",
                start.note);
            const machines = start.verbs();
            expect("stepping into the machines, this one first, Wherever It Fits last",
                names(machines) === "alpha, beta, gamma, delta, epsilon, Wherever It Fits",
                names(machines));
            const [here, away, other, room, unlisted, anywhere] = machines;
            expect("this machine says so", here.note === "this machine" && !here.gone, here.note);
            expect("one that can't take it stays, dimmed, saying why",
                away.gone && away.note === "out of reach", `${away.gone} ${away.note}`);
            expect("one that can take it says how it stands, as Machines says it",
                !other.gone && other.note === "ready \u00b7 on battery 40%", other.note);
            expect("Wherever It Fits says where", anywhere.note === "on alpha", anywhere.note);
            here.run();
            expect("starting it on the machine chosen",
                JSON.stringify(Sessions.startedOn)
                    === JSON.stringify(["alpha", "QEST-20261003-PROMPT", `${root.here}/session`]),
                JSON.stringify(Sessions.startedOn));
            // The folder each start names: the quest's on a machine of his own, none
            // on a room, which holds none of his, and the quest's again on one the node
            // lists no record of and where the node places it, since a folder a machine
            // lacks is refused in words and none named begins at home with nothing said.
            const asked = [other, room, unlisted, anywhere].map(row => {
                row.run();
                return Sessions.startedOn;
            });
            const tree = `${root.here}/session`;
            expect("each start names the quest's folder but a room's, and Wherever It Fits"
                + " leaves the machine to the node", JSON.stringify(asked) === JSON.stringify([
                    ["gamma", "QEST-20261003-PROMPT", tree],
                    ["delta", "QEST-20261003-PROMPT", ""],
                    ["epsilon", "QEST-20261003-PROMPT", tree],
                    ["", "QEST-20261003-PROMPT", tree]]), JSON.stringify(asked));
            root.realmsDrawn(prompt);
            Sessions.places = [];

            // A session with it loaded, as the node tells its sessions and
            // Sessions holds its window.
            Sessions.running = [{
                address: "WCJQSG",
                window: { id: 7 },
                presence: { owns: ["mesh"], quest: "QEST-20261003-PROMPT" }
            }];
            root.waiting = "its session heard";
            root.changesBefore = root.changes;
            root.linesBefore = theQuests.saidKept.worked;
            // Its record says what its cell is for, as the node lists a
            // mission, and its presence where it stands, as the harness writes
            // a strip: it has waited three days and an hour, so its age reads
            // the same whenever this runs.
            const ago = ms => new Date(Date.now() - ms).toISOString();
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "running",
                mission: { purpose: "The prompt reads at a glance",
                    end: { when: "he says it does" } },
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT",
                    strip: { now: { text: "Setting its type", at: ago(5 * 60000) },
                        waitingOn: { text: "the theme's merge", at: ago(73 * 3600000) } } } }] });
        } catch (error) {
            fail(error.message);
        }
    }

    // Return goes to the session that has it loaded, and its row is that
    // session's window.
    function sessionHeard() {
        if (root.waiting !== "its session heard")
            return;
        root.waiting = "the session's cases";
        try {
            // Read again a stage on, nothing searched since the cases that list over an
            // ask read theirs: a drop said after those, by an answer come in another
            // order, is counted here.
            expect("no answer said itself dropped after the last did",
                root.dropped.length === root.droppedByThen,
                JSON.stringify(root.dropped.slice(root.droppedByThen)));
            const lines = theQuests.saidKept.worked - root.linesBefore;
            expect("a row told among as many has its line worked out, not every row's, and the"
                + " launcher is told", root.changes > root.changesBefore && lines > 0
                && lines < theQuests.all.length,
                `${root.changes - root.changesBefore} told, ${lines} lines`);
            const held = theQuests.everything()[1];
            expect("a loaded one says that it waits and how long, then names its session",
                held.side === "ramus \u00b7 primordial \u00b7 waiting 3 d \u00b7 WCJQSG"
                && held.verb === "go to", held.side);
            // What its cell is for, then what it waits on and does now, in the
            // strip's own names, where its summary read: nothing typed to it.
            expect("it reads what it is for and where it stands", held.reads
                === "The prompt reads at a glance. Waiting on: the theme's merge. "
                + "Now: Setting its type.", held.reads);
            const stood = held.verbs();
            expect("stepping in says each as a fact, after its status", names(stood)
                === "Go To Its Session, ID, Status, For, Done When, Waiting On, Now, "
                + "Last Touched, Part Of, Folder", names(stood));
            const [purpose, done, waits, now] = stood.slice(3, 7);
            expect("a mission's words are its note, and Return copies them",
                purpose.note === "The prompt reads at a glance" && purpose.side === ""
                && purpose.copies() === purpose.note && done.note === "he says it does",
                `${purpose.note} | ${purpose.side} | ${done.note}`);
            expect("a line says when it was said beside its words",
                waits.note === "the theme's merge" && waits.side !== ""
                && waits.copies() === waits.note
                && now.note === "Setting its type" && /\b5 min\b/.test(now.side),
                `${waits.note} | ${waits.side} | ${now.note} | ${now.side}`);
            expect("a loaded one is its session's window", held.is === "window:7", held.is);
            held.run();
            expect("going to its session", JSON.stringify(Niri.acted) === '{"FocusWindow":{"id":7}}',
                JSON.stringify(Niri.acted));
            expect("its step says so", held.verbs()[0].name === "Go To Its Session" && held.verbs()[0].verb === "go to",
                held.verbs()[0].name);
            // Its Cell is of the cell its session is: the doors are handed
            // the address that session goes by, never the quest's id, and
            // place the act themselves (Doors.js's withAct).
            const handed = [];
            theLauncher.sources = [{ settings: { name: "doors" },
                withCell: (acts, address, name, verb) => {
                    handed.push([names(acts.slice(0, 1)), address, name, verb ?? null]);
                    return acts;
                } }];
            held.verbs();
            expect("a quest with a session hands the doors its session's address for Its Cell",
                JSON.stringify(handed) === JSON.stringify([["Go To Its Session", "WCJQSG",
                    held.name, null]]), JSON.stringify(handed));
            theLauncher.sources = [];
            // What a row is is read at each telling: its session in
            // another window, slept and woken with no row told, the launcher
            // is told its rows changed, and that row's line alone is worked
            // out again.
            const toldBy = root.changes;
            const linesBy = theQuests.saidKept.worked;
            Sessions.running = [Object.assign({}, Sessions.running[0], { window: { id: 8 } })];
            theLauncher.wanting = false;
            theLauncher.wanting = true;
            expect("its session in another window, the launcher is told, its line alone worked"
                + " out", root.changes === toldBy + 1 && theQuests.saidKept.worked === linesBy + 1
                && held.is === "window:8", JSON.stringify([root.changes - toldBy,
                    theQuests.saidKept.worked - linesBy, held.is]));
            // A line kept is the line its row would say now, for every row
            // Quests tells, after a row's telling and a session's move
            // (Y2YBTS, 2026-12-08), so a kept line hides no change from
            // what compares them.
            const dishonest = theQuests.all.filter((row, at) => theQuests.saidKept.told.lines[at]
                !== RowsTold.own(row));
            expect("each row's line as Quests keeps it is the line it would say now",
                theQuests.saidKept.told.lines.length === theQuests.all.length
                && dishonest.length === 0, names(dishonest));
            Sessions.running = [Object.assign({}, Sessions.running[0], { window: { id: 7 } })];
            theLauncher.wanting = false;
            theLauncher.wanting = true;

            // Open at home as a kept opening fills in, Quests isn't wanted
            // before its turn to wake, and its session parks, as the node
            // tells sessions parking and waking all day.
            root.told = [];
            root.counted = theQuests.tally.rows;
            root.waiting = "told away";
            theLauncher.open = true;
            theLauncher.wanting = false;
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "parked",
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT" } }] });
        } catch (error) {
            fail(error.message);
        }
    }

    // A moment for what's told away to settle, since rows made ahead of the
    // step back are made off the frame that draws it.
    Timer {
        id: settled

        interval: 200
        onTriggered: root.filledAtHome()
    }

    // Filling in at home, or under a viewer's command line, no row is made
    // ahead, in the frames the opening keeps short; stepped into another
    // place, the row told is.
    function filledAtHome() {
        if (root.waiting !== "told away")
            return;
        try {
            expect("no row made ahead as an opening fills in at home",
                theQuests.tally.rows === root.counted,
                `${theQuests.tally.rows - root.counted} rows: ${theQuests.tally.lately.join(", ")}`);
            // A chord, or a kept opening, holds its place's step as it
            // opens, before that place has woken, and then as it wakes its
            // sources: each alone.
            theLauncher.opening = true;
            theLauncher.held = [{ row: { from: theLauncher } }];
            root.settleThen(root.filledOpening);
        } catch (error) {
            fail(error.message);
        }
    }

    function filledOpening() {
        try {
            expect("nor as an opening holds another place's step",
                theQuests.tally.rows === root.counted, rowsSince());
            theLauncher.waking = true;
            theLauncher.opening = false;
            root.settleThen(root.filledInPlace);
        } catch (error) {
            fail(error.message);
        }
    }

    function filledInPlace() {
        try {
            expect("nor as an opening wakes another place's sources",
                theQuests.tally.rows === root.counted, rowsSince());
            theLauncher.viewing = true;
            theLauncher.waking = false;
            settledViewing.start();
        } catch (error) {
            fail(error.message);
        }
    }

    Timer {
        id: settledViewing

        interval: 200
        onTriggered: root.viewed()
    }

    function viewed() {
        try {
            expect("nor under a viewer's command line", theQuests.tally.rows === root.counted,
                `${theQuests.tally.rows - root.counted} rows`);
            theLauncher.viewing = false;
            settledElsewhere.start();
        } catch (error) {
            fail(error.message);
        }
    }

    Timer {
        id: settledElsewhere

        interval: 200
        onTriggered: root.steppedBack()
    }

    // Stepped back home, Quests is wanted again, and a quest's row told
    // while it wasn't is drawn as it is now, with nothing made on the step:
    // Joel's "\u2190 now" made 31 to 37 rows at each, all told away, as
    // its session parked or woke or its folder moved (2026-11-23).
    function steppedBack() {
        if (root.waiting !== "told away")
            return;
        try {
            expect("the row told made ahead in another place", theQuests.tally.rows > root.counted,
                "none made");
            // Its session runs again while the launcher stays there, as
            // an opening there wakes its sources.
            root.counted = theQuests.tally.rows;
            root.waiting = "told elsewhere";
            root.told = [];
            root.toldWaits = root.toldElsewhere;
            theLauncher.waking = true;
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "running",
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT" } }] });
        } catch (error) {
            fail(error.message);
        }
    }

    // Told while already in another place, the row is made there once its
    // sources have woken, with nothing else changed.
    function toldElsewhere() {
        try {
            expect("no row made while another place's sources wake",
                theQuests.tally.rows === root.counted, rowsSince());
            theLauncher.waking = false;
            root.settleThen(root.wokenElsewhere);
        } catch (error) {
            fail(error.message);
        }
    }

    // Owed more rows than a turn makes, one a frame, as Joel's 31 to 37
    // and 224 are eight a frame: a session holds only the quest it has
    // loaded (modules/quests/src/holder.rs), so another, LPTOPS, takes the
    // laptop's, and both rows are told.
    function laptopSession(standing) {
        return { key: "session:LPTOPS", standing,
            presence: { addresses: ["LPTOPS"], quest: "QEST-20261001-LAPTOP" } };
    }
    function wokenElsewhere() {
        try {
            expect("a row told while in another place made ahead there once woken",
                theQuests.tally.rows > root.counted, "none made");
            // A turn set to make none still makes one, rather than frames
            // spun making nothing.
            theQuests.served.aheadEachTurn = 0;
            theLauncher.framesHeld = true;
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.waiting = "a batch owed";
            root.toldWaits = root.batchOwed;
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "parked",
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT" } },
            laptopSession("running")] });
        } catch (error) {
            fail(error.message);
        }
    }

    function batchOwed() {
        try {
            const told = ["row:quests:QEST-20261001-LAPTOP", "row:quests:QEST-20261003-PROMPT"];
            expect("both rows told", told.every(key => root.told.includes(key)),
                root.told.join(", "));
            expect("none made before the frame", theQuests.tally.rows === root.counted,
                rowsSince());
            theLauncher.drawFrame();
            expect("one made a frame", theQuests.tally.rows === root.counted + 1, rowsSince());
            theLauncher.drawFrame();
            expect("the next the frame after", theQuests.tally.rows === root.counted + 2,
                rowsSince());
            expect("nor a turn past those owed", theLauncher.framed.length === 0
                && Object.keys(theQuests.served.owedAhead).length === 0,
                `${theLauncher.framed.length} waiting, `
                + `${Object.keys(theQuests.served.owedAhead).join(", ")} owed`);
            // Told again, both are made in the one frame, the one that
            // throws as it's made among them.
            theQuests.served.aheadEachTurn = 8;
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.waiting = "a row that throws";
            root.toldWaits = root.aRowThrows;
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "running",
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT" } },
            laptopSession("parked")] });
        } catch (error) {
            fail(error.message);
        }
    }

    // A row that throws as it's made ahead, the first owed, once it's
    // made, is let go for its step back, not left made, and the rest made
    // still, none left waiting on a frame; its making is felt as Quests'
    // ahead, as a frame it stalls says who held it.
    function aRowThrows() {
        const served = theQuests.served;
        const making = served.make;
        const owed = Object.keys(served.owedAhead);
        const [throwing, rest] = owed;
        // Each time the row's key was read, and threw.
        let threw = 0;
        try {
            expect("both owed", owed.length === 2, owed.join(", "));
            // The row made of it throws as its key is read, which rowAt
            // does once it's written it as made, to name it as made of
            // its record, and which letting it go does too. It's made as
            // ever, so it's counted, and given back as a row of its own
            // with the getter from the start: turned into a getter in
            // place, a field breaks every row of its shape (Member.js).
            served.make = (row, key) => {
                const madeRow = making(row, key);
                if (key !== throwing)
                    return madeRow;
                return Object.defineProperty({}, "key", { get: () => {
                    threw += 1;
                    throw new Error("a row broke");
                } });
            };
            theLauncher.felt = [];
            theLauncher.drawFrame();
            served.make = making;
            expect("the rest made, though the first owed threw",
                theQuests.tally.rows === root.counted + 2 && rest in served.made, rowsSince());
            // Made is all rowAt wrote of it before it threw.
            expect("the one that threw let go for its step back, not left made",
                threw > 0 && !(throwing in served.made),
                JSON.stringify({ threw, made: throwing in served.made }));
            expect("and none left waiting on a frame", theLauncher.framed.length === 0
                && Object.keys(served.owedAhead).length === 0,
                `${theLauncher.framed.length} waiting, `
                + `${Object.keys(served.owedAhead).join(", ")} owed`);
            expect("felt as Quests' ahead", theLauncher.felt.includes("quests ahead"),
                theLauncher.felt.join(", "));
            // Its step back makes it whole.
            served.rowAt(throwing);
            expect("made whole once wanted", throwing in served.made, "not made");
            // The laptop's told again, it waits on the next frame as the
            // launcher shuts; the prompt's stays made, to be told shut.
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.waiting = "a batch waiting";
            root.toldFor = "row:quests:QEST-20261001-LAPTOP";
            root.toldWaits = root.batchWaiting;
            tell("session", { changed: [laptopSession("running")] });
        } catch (error) {
            served.make = making;
            fail(error.message);
        }
    }

    // Shut with a batch waiting on its frame, the close runs it in its own
    // turn, which makes none, though the rows' drawn hasn't followed the
    // close yet, as the order Qt tells the two in leaves open, so the row
    // stays owed; a row made, told while shut with that place's step still
    // held, as a kept place leaves it, is owed, not made, until its while
    // shut is up.
    function batchWaiting() {
        const prompt = "row:quests:QEST-20261003-PROMPT";
        try {
            expect("a batch waits on the frame, the prompt's row made and not owed",
                theLauncher.framed.length > 0
                && JSON.stringify(Object.keys(theQuests.served.owedAhead))
                    === JSON.stringify(["row:quests:QEST-20261001-LAPTOP"])
                && prompt in theQuests.served.made,
                `${theLauncher.framed.length} waiting, `
                + `${Object.keys(theQuests.served.owedAhead).join(", ")} owed`);
            theQuests.served.drawn = true;
            theLauncher.open = false;
            theQuests.served.drawn = Qt.binding(() => theLauncher.open);
            // The stand-in's close runs what waits on a frame, as Launcher.qml's does, so the
            // batch has run by now: one still waiting would run in a later case, and this
            // would prove nothing of makeAhead's guard on the launcher's open.
            expect("a close with a batch waiting runs it and makes none",
                theLauncher.framed.length === 0 && !theQuests.served.aheadWaiting
                && theQuests.tally.rows === root.counted,
                `${theLauncher.framed.length} waiting, `
                + `ahead ${theQuests.served.aheadWaiting ? "still" : "not"} waiting, `
                + rowsSince());
            theLauncher.framesHeld = false;
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.toldFor = prompt;
            root.toldWaits = root.toldShut;
            // The prompt's session parks, told shut, and the laptop's
            // ends, so its quest is held by none again for the cases after.
            tell("session", { changed: [{ key: "session:WCJQSG", standing: "parked",
                presence: { addresses: ["WCJQSG"], quest: "QEST-20261003-PROMPT" } },
            laptopSession("ended")] });
        } catch (error) {
            fail(error.message);
        }
    }

    function toldShut() {
        try {
            expect("no row made shut, though a step stays held", theQuests.tally.rows === root.counted,
                `${theQuests.tally.rows - root.counted} rows`);
            const served = theQuests.served;
            const prompt = "row:quests:QEST-20261003-PROMPT";
            expect("the row made, told shut, owed and not made",
                prompt in served.owedAhead && !(prompt in served.made),
                JSON.stringify({ owed: prompt in served.owedAhead, made: prompt in served.made }));
            // The stand-in itself, which the cases' frames are drawn by:
            // shut, an opening that ends unopened runs what waited on a
            // frame then, as Launcher.qml's unopened does, so a case
            // can't pass on work the stand-in never ran. Launcher.qml's
            // own is out of this check's reach.
            let ran = false;
            theLauncher.opening = true;
            theLauncher.afterFrame(() => ran = true);
            const heldBack = !ran;
            const waitsBegun = served.aheadShutWaiting;
            theLauncher.opening = false;
            expect("the stand-in's opening holds what waits on a frame, run once it ends unopened",
                heldBack && ran, JSON.stringify([heldBack, ran]));
            expect("an opening that ends unopened starts the owed rows' while again",
                !waitsBegun && served.aheadShutWaiting,
                JSON.stringify([waitsBegun, served.aheadShutWaiting]));
            // An opening begun, not yet open, the rows owed wait no while
            // and a turn of the rows made shut makes none, nor once it's
            // open; shut again, they wait theirs from its start.
            served.aheadEachTurn = 1;
            theLauncher.opening = true;
            const waitsOpening = served.aheadShutWaiting;
            served.makeShut();
            theLauncher.open = true;
            theLauncher.opening = false;
            const waitsOpen = served.aheadShutWaiting;
            served.makeShut();
            const whileOpen = theQuests.tally.rows - root.counted;
            theLauncher.open = false;
            expect("the rows owed wait their while only shut, none made as an opening begins",
                whileOpen === 0 && !waitsOpening && !waitsOpen && served.aheadShutWaiting
                && Object.keys(served.owedAhead).length === 2,
                `${whileOpen} made, ${Object.keys(served.owedAhead).join(", ")} owed, waiting `
                + JSON.stringify([waitsOpening, waitsOpen, served.aheadShutWaiting]));
            // Their while up, the clock itself makes a turn's worth, one
            // here, and the rest a turn on.
            root.shutTurnsOn = 0;
            served.aheadShutTurn = 1;
            root.shutRests = root.madeShut;
            served.aheadShutAfter = 1;
        } catch (error) {
            fail(error.message);
        }
    }

    // Shut, the rows owed are made once their while is up, so opening
    // there again makes none.
    function madeShut() {
        try {
            const served = theQuests.served;
            expect("the rows owed at the close and told shut made shut, once their while is up,"
                + " a turn's worth and then the rest a turn on",
                theQuests.tally.rows - root.counted === 2 && root.shutTurnsOn === 1
                && "row:quests:QEST-20261003-PROMPT" in served.made
                && "row:quests:QEST-20261001-LAPTOP" in served.made
                && Object.keys(served.owedAhead).length === 0,
                `${theQuests.tally.rows - root.counted} made, ${root.shutTurnsOn} turns on, `
                + `${Object.keys(served.owedAhead).join(", ")} owed`);
            // None owed, none waits; the first row owed shut starts its
            // while, and its turn finds that one made already.
            const idle = served.aheadShutWaiting;
            served.owe("row:quests:QEST-20261001-LAPTOP");
            const owing = served.aheadShutWaiting;
            served.makeShut();
            expect("a row owed while shut starts its while, none waiting before",
                !idle && owing && Object.keys(served.owedAhead).length === 0
                && theQuests.tally.rows - root.counted === 2,
                JSON.stringify([idle, owing, Object.keys(served.owedAhead)]));
            served.aheadEachTurn = 8;
            root.counted = theQuests.tally.rows;
            theLauncher.open = true;
            root.settleThen(root.reopenedElsewhere);
        } catch (error) {
            fail(error.message);
        }
    }

    function reopenedElsewhere() {
        try {
            const before = theQuests.tally.rows;
            const served = theQuests.served;
            expect("open there again, the rows made shut stand and none is made",
                before - root.counted === 0 && Object.keys(served.owedAhead).length === 0,
                `${before - root.counted} made, ${Object.keys(served.owedAhead).join(", ")} owed`);
            theLauncher.held = [];
            theLauncher.wanting = true;
            const prompt = theQuests.everything()[1];
            expect("the row told away drawn as it is now",
                prompt.verb !== "go to" && prompt.side.endsWith("WCJQSG"),
                `${prompt.verb} ${prompt.side}`);
            expect("the step back makes no row", theQuests.tally.rows === before,
                `${theQuests.tally.rows - before} rows: ${theQuests.tally.lately.join(", ")}`);
            // Slept and woken with nothing told, the rows are a new list of
            // the very rows: no line is worked out and the launcher isn't
            // told. Stepped below one, they're said whole from what was
            // told last, so a step with nothing moved tells nothing; let
            // go, they're said whole once more, then told again, every
            // line worked out once and none after.
            const steady = theQuests.all[0];
            const wake = () => {
                theLauncher.wanting = false;
                theLauncher.wanting = true;
                return [theQuests.saidKept.worked, root.changes, theQuests.saidKept.told === null];
            };
            const rested = [theQuests.saidKept.worked, root.changes, false];
            expect("slept and woken with nothing told, no line is worked out and nothing told",
                JSON.stringify(wake()) === JSON.stringify(rested)
                && theQuests.all[0] === steady, JSON.stringify(rested));
            theLauncher.held = [{ row: { from: theQuests } },
                { row: { key: steady.key }, rows: steady.verbs() }];
            const stepped = wake();
            theLauncher.held = [];
            const letGo = wake();
            const toldAgain = wake();
            const after = wake();
            const every = [rested[0] + theQuests.all.length, rested[1], false];
            expect("stepped below a row and let go with nothing moved, said whole and nothing told,"
                + " then every line worked out once", JSON.stringify([stepped, letGo, toldAgain,
                    after]) === JSON.stringify([[rested[0], rested[1], true],
                    [rested[0], rested[1], true], every, every]),
                JSON.stringify([rested, stepped, letGo, toldAgain, after]));
            // A step let go again, the rows said whole, then a session in
            // another window: the first telling after has nothing kept to
            // tell by, and tells the launcher all the same.
            const moving = theQuests.all.find(row => row.is === "window:7");
            theLauncher.held = [{ row: { from: theQuests } },
                { row: { key: steady.key }, rows: steady.verbs() }];
            wake();
            theLauncher.held = [];
            wake();
            const movedBy = root.changes;
            Sessions.running = [Object.assign({}, Sessions.running[0], { window: { id: 9 } })];
            wake();
            expect("a row that moved is told at the first telling after a step is let go",
                root.changes === movedBy + 1 && moving?.is === "window:9",
                JSON.stringify([root.changes - movedBy, moving?.is]));
            // Asleep, another quest is told; the step below the row that
            // moved waits on that telling.
            theLauncher.wanting = false;
            root.told = [];
            root.toldFor = "row:quests:QEST-20261004-STICK";
            root.toldWaits = () => root.steppedAsAnotherMoved(moving);
            tell("quest", { changed: [{ key: "quest:QEST-20261004-STICK",
                title: "Wait on the stick a while" }] });
        } catch (error) {
            fail(error.message);
        }
    }

    // Stepped below a row as another's moved: the launcher is told its own
    // rows changed as it stepped, out of sight, since the held row's own
    // line is what was told last, its session's new window in it. Compared
    // with what was said whole before that telling, the change would read
    // as the key's act on screen.
    function steppedAsAnotherMoved(moving) {
        try {
            const toldBy = root.changes;
            theLauncher.held = [{ row: { from: theQuests } },
                { row: { key: moving.key }, rows: moving.verbs() }];
            theLauncher.wanting = true;
            expect("a step below a row told since, as another's moved, is told out of sight",
                root.changes === toldBy + 1 && JSON.stringify(root.lastChange)
                === JSON.stringify(["its own rows as it stepped", true]),
                JSON.stringify([root.changes - toldBy, root.lastChange]));
            theLauncher.held = [];
            Sessions.running = [Object.assign({}, Sessions.running[0], { window: { id: 7 } })];
            theLauncher.wanting = false;
            theLauncher.wanting = true;
            heardShutNext();
        } catch (error) {
            fail(error.message);
        }
    }

    // Shut, the node tells every quest again, as the harness writes its
    // list.
    function heardShutNext() {
        try {
            theLauncher.open = false;
            root.made = theQuests.looksThrough();
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.waiting = "heard shut";
            theLauncher.wanting = false;
            // The node tells every quest again as the harness writes its
            // list, heard anew, and the new one whole.
            tell("quest", { changed: root.open.map(one => ({ key: one.key, heard: 2 })).concat([
                quest("QEST-20261020-NEWONE", "Newly made", "quest", { status: "active",
                    priority: "someday", rank: 1, updated: "2026-10-20" })
            ]) });
        } catch (error) {
            fail(error.message);
        }
    }

    // Heard while shut, nobody sees a quest's row, so none is made, and
    // Joel's shut launcher made 184 in 240 s (2026-11-10); wanted again,
    // the new one is made.
    function heardShut() {
        if (root.waiting !== "heard shut")
            return;
        try {
            expect("no row made shut", theQuests.tally.rows === root.counted,
                `${theQuests.tally.rows - root.counted} rows`);
            expect("the rows last made still given", theQuests.all.length === 3,
                `${theQuests.all.length} rows`);
            // Every quest was told again as the list was written, and
            // every quest's row was once made again at each, 1,063 on
            // Joel's shell (2026-11-10): the daemon tells only the new one.
            const told = root.told.slice().sort().join(", ");
            expect("only the new quest's row and the count told",
                told === "row:quests:QEST-20261020-NEWONE, summary:quests", told);
            root.waiting = "the quest made since";
            theLauncher.wanting = true;
        } catch (error) {
            fail(error.message);
        }
    }

    function since() {
        if (root.waiting !== "the quest made since")
            return;
        root.waiting = "the change heard";
        whenFound("newly", found => root.madeSince(found));
    }

    function madeSince(found) {
        try {
            expect("a quest made since", names(found) === "Newly made", names(found));
            expect("after the open ones it ranks below", theQuests.everything()[3]?.name
                === "Newly made", names(theQuests.everything()));
            const now = theQuests.looksThrough();
            const remade = root.made.filter(row => !now.includes(row));
            expect("every other quest's row kept", remade.length === 0, names(remade));
            expect("one row made, for the new quest", theQuests.tally.rows - root.counted === 1,
                `${theQuests.tally.rows - root.counted} rows`);
            // The list written again with nothing moved but when each was
            // heard, then the new one let go, then the ended one retired
            // and retitled: only the one let go and the count are told,
            // since the ended one isn't served, and is found as it is now.
            root.made = now;
            root.counted = theQuests.tally.rows;
            root.told = [];
            root.waiting = "only those heard";
            tell("quest", { changed: root.open.map(one => ({ key: one.key, heard: 3 }))
                .concat([{ key: "quest:QEST-20261020-NEWONE", heard: 3 }]) });
            tell("quest", { gone: ["quest:QEST-20261020-NEWONE"] });
            tell("ended-quest", { changed: [{ key: "ended-quest:QEST-20250105-BANNER",
                status: "retired", title: "Retune the banner" }] });
        } catch (error) {
            fail(error.message);
        }
    }

    // A change tells only the rows it moves, and the rest are kept.
    function onlyThoseHeard() {
        if (root.waiting !== "only those heard")
            return;
        root.waiting = "the retired one found";
        onceFound("retune banner", found => root.retiredFound(found));
    }

    function retiredFound(found) {
        root.waiting = "the end";
        try {
            const told = Array.from(new Set(root.told)).sort().join(", ");
            expect("told only the one let go and the count", told
                === "row:quests:QEST-20261020-NEWONE, summary:quests", told);
            const now = theQuests.looksThrough();
            const banner = found[0];
            expect("the retired one found as it is now", names(found) === "Retune the banner"
                && banner.glyph === Theme.glyph.cancelled, `${names(found)} ${banner.glyph}`);
            const remade = root.made.filter(row => !now.includes(row)
                && row.key !== "quest:QEST-20261020-NEWONE" && row.key !== banner.key);
            expect("every other quest's row kept", remade.length === 0, names(remade));
            expect("one row made, for the one retired found",
                theQuests.tally.rows - root.counted === 1,
                `${theQuests.tally.rows - root.counted} rows`);
            expect("counted again", theQuests.counted() === "3 open, 1 apical",
                theQuests.counted());
            // A terminal's find is followed by no closing, so the launcher
            // tells each collection to let go itself (searchRests): the
            // answer held goes, and one still asked is no longer awaited.
            const held = theQuests.searchedThrough.searchState();
            expect("the answer found is held until it's let go",
                held.foundWords === "retune banner", JSON.stringify(held));
            // Its answer come, none is coming: how every find that found ends,
            // well before anything tells the collection to rest. Asked with
            // the find's own words, so its awaits is judged as well as the
            // search's asking (council 000015 over #8612).
            // The asking can itself ask, so a failure prints the search as it
            // stood after it (council 000016).
            const stillComing = theQuests.findingStill("retune banner");
            expect("a find is told none is coming once its answer came", stillComing === false,
                JSON.stringify(theQuests.searchedThrough.searchState()));
            root.pending = null;
            theQuests.search("banner");
            expect("words asked afresh are still asked",
                theQuests.searchedThrough.searchState().asking === "banner",
                JSON.stringify(theQuests.searchedThrough.searchState()));
            // A terminal's find is told an answer is coming for as long as
            // one is asked through its ReadyRows, whatever its own awaits
            // says: no words await none here, so only the search still
            // asked says so (Provider.qml's findingStill), as it does for
            // Programs, Code, Tabs and Capture, which await nothing.
            const coming = theQuests.findingStill("");
            theQuests.searchRests();
            expect("a find is told an answer is coming only while one is asked",
                coming === true && theQuests.findingStill("") === false,
                `${coming} then ${theQuests.findingStill("")}`);
            const rested = theQuests.searchedThrough.searchState();
            expect("told to rest, it lets go of what it found and what it asked",
                rested.foundWords === null && rested.asking === ""
                && rested.ended === held.ended + 1, JSON.stringify(rested));
            Qt.callLater(root.movedCases);
        } catch (error) {
            fail(error.message);
        }
    }

    // The asks file the daemon reads for what moved, which the check
    // writes before the daemon starts, and a case writes again.
    FileView {
        id: asksFile
        path: Quickshell.env("ASKS")
        blockWrites: true
    }
    readonly property string askedAt: "2026-11-20T10:00:00-05:00"

    // What Moved as Quests makes it from what the daemon serves: nothing
    // of the asks there at its start; an ask landing for an open quest is
    // that quest's own row, named and acted on as Quests' is, saying what
    // landed; a quest's own row changing tells what moved again; and given
    // back as looked at, it goes.
    function movedCases() {
        root.waiting = "what moved first";
        try {
            expect("nothing of the asks there at the start", theQuests.moved().length === 0,
                JSON.stringify(theQuests.served.held["moved:quests"]));
            const revision = theQuests.movedRevision;
            theQuests.served.heard(["row:quests:QEST-20261001-LAPTOP"], []);
            theQuests.served.heard(["summary:quests"], []);
            expect("a quest's own row tells what moved again, and nothing else does",
                theQuests.movedRevision === revision + 1,
                `${revision} to ${theQuests.movedRevision}`);
            const first = { at: root.askedAt, owner: "LAPTOP", words: "the first",
                landed: root.askedAt };
            const next = { at: root.askedAt, owner: "LAPTOP (PROMPT)", words: "the dock",
                landed: root.askedAt };
            // One not landed moves too, so landed and moved count apart.
            const open = { at: root.askedAt, owner: "LAPTOP", words: "the cable" };
            root.waiting = "what moved heard";
            asksFile.setText([first, next, open].map(one => `${JSON.stringify(one)}\n`).join(""));
        } catch (error) {
            fail(error.message);
        }
    }
    Connections {
        target: theQuests

        function onMovedRevisionChanged() {
            const moved = theQuests.moved();
            if (root.waiting === "what moved heard" && moved.length === 1)
                Qt.callLater(root.movedHeard);
            if (root.waiting === "what moved looked at once" && moved.length === 1
                    && moved[0].note === "taken on: the cable")
                Qt.callLater(root.movedLookedOnce);
            if (root.waiting === "what moved looked at" && moved.length === 0)
                Qt.callLater(() => Qt.exit(0));
        }
    }

    function movedHeard() {
        if (root.waiting !== "what moved heard")
            return;
        root.waiting = "what moved looked at";
        try {
            const row = theQuests.moved()[0];
            const own = theQuests.looksThrough()
                .find(one => one.key === "quest:QEST-20261001-LAPTOP");
            expect("the quest that moved is its own row, named as it is",
                row.key === own.key && row.name === "Bootstrap the laptop"
                    && row.name === own.name,
                JSON.stringify([row.key, row.name]));
            expect("saying what landed where its note was", row.note === "landed: the dock",
                row.note);
            // Now asks at every opening: with nothing told since, it's the
            // row it was, and none is made.
            const madeBy = theQuests.tally.rows;
            expect("asked again with nothing told since, it's the row it was, none made",
                theQuests.moved()[0] === row && theQuests.tally.rows === madeBy,
                `${theQuests.tally.rows - madeBy} rows: ${theQuests.tally.lately.join(", ")}`);
            // A next date is worded as the row is made, so a kept row is
            // made anew once its side would say another day, as a night
            // passing makes it. No case can turn the clock, so the date is
            // moved instead, in the array it was served in, to the middle
            // of a minute so a second more words the same.
            const told = theQuests.searchedThrough.held["moved:quests"].moved[0];
            const aDay = 86400000;
            const midMinute = Math.floor(Date.now() / 60000) * 60000 + 30000;
            told.side.push({ at: midMinute + 2 * aDay, as: "moment", said: "next {time}" });
            const dated = theQuests.moved()[0];
            expect("one whose side would say a day is made anew, saying it",
                dated !== row && dated.side.startsWith("next "), dated.side);
            // Kept by its words, not by what was served: a second on it
            // says the same, as it does until the day turns, and is the
            // row it was.
            told.side[told.side.length - 1].at += 1000;
            expect("its date a second on, saying the same, it's the row it was",
                theQuests.moved()[0] === dated, theQuests.moved()[0].side);
            told.side[told.side.length - 1].at += 40 * aDay;
            const later = theQuests.moved()[0];
            expect("and again once that day reads otherwise, its array the one it was",
                later !== dated && later.side !== dated.side, `${dated.side}, ${later.side}`);
            told.side.pop();
            // What What Moved's drawer counts, as the daemon served it: the
            // two asks that moved since the start, one of them landed.
            expect("its asks counted as the daemon served them",
                JSON.stringify(row.movedAsks) === JSON.stringify({ landed: 1, moved: 2 }),
                JSON.stringify(row.movedAsks));
            expect("acted on as the quest's own row is",
                JSON.stringify(row.verbs().map(verb => verb.name))
                    === JSON.stringify(own.verbs().map(verb => verb.name)),
                JSON.stringify(row.verbs().map(verb => verb.name)));
            const seen = theQuests.movedSeen();
            expect("what it shows of the ask that moved", seen.length === 1
                && seen[0].key === `${root.askedAt}\tthe dock`, JSON.stringify(seen));
            root.waiting = "what moved looked at once";
            theQuests.looked(seen);
        } catch (error) {
            fail(error.message);
        }
    }

    // The ask taken on behind the landing wasn't named by the note, so
    // the daemon never counted it as seen (moved.rs's record): the row
    // stays, saying it now, and goes once that is looked at too.
    function movedLookedOnce() {
        if (root.waiting !== "what moved looked at once")
            return;
        root.waiting = "what moved looked at";
        try {
            const row = theQuests.moved()[0];
            expect("an ask its note didn't name is counted at the next look",
                JSON.stringify(row.movedAsks) === JSON.stringify({ landed: 0, moved: 1 }),
                JSON.stringify(row.movedAsks));
            theQuests.looked(theQuests.movedSeen());
        } catch (error) {
            fail(error.message);
        }
    }
}
