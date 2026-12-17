// Drives the shell's client of a daemon (modules/quickshell/Daemon.qml)
// against the real people daemon (modules/people), with two sources stood
// in for, one asked (daemon-source.sh) and one saying everyone
// unasked (daemon-roster.sh), through Quickshell itself. With no
// daemon running the client says it isn't answering and gives a get none
// at once; once the daemon starts the client connects by itself and says
// hello, which names the source; a watch narrowed to those listed holds
// them alone; one not live holds nothing until it's refreshed, and then
// holds its kind, watched no longer; one paced by a frame watches only
// once its frame is drawn, and one begun again before then is answered
// once it's drawn; one whose pace is lifted, as the launcher opens, is
// asked again once its frame is drawn; a search's answer is given to it and never held; one no
// source knows any more is let go; the keys it watches ahead come to be
// held, asked ahead; a get is answered by id, asked as a step-in; one
// the shell lets go with an ask in flight goes, its ask given none, and
// says so as let go, read from the log; the daemon stopping is said,
// keeping what was held and giving a get none,
// unless the client is one that lets what it held go in a gap; and once
// it starts again, the client connects again by itself, asks ahead
// again, and the one that let go holds again. A client of a daemon
// holding two kinds, as Google's does, stood in for
// (daemon-kinds.py), holds records of both over one connection,
// and names both in the watch ahead too, and its watch ahead emptied is
// unwatched, so the daemon hears the keys let go. A client of a daemon that says
// only what differs, as mycelium's node does, lays a change over the
// record it holds, letting go a field said as null, and one it asked deep,
// as hello offers, mended with only what moved inside it, while one asked
// nothing deep is replaced whole. A client of a kind
// with no records knows it holds none once it's answered, and one whose
// answer is the whole of its kind, as the node's is, lets go what went in
// a gap, and one whose answer is whole only of some records lets go only
// those. What each message changed and let go is heard apart, a key let
// go never said as changed, and a whole answer says only the keys whose
// records differ from what was held and those it dropped, so a rewatch
// answered with the same records hears nothing, and lets go nothing
// watched ahead, which it never names. Records keyed as names every
// object inherits, "__proto__" among them, are held as any other, and
// one never held is never said as let go. A handler of a told change
// reads when its line was heard, and one of a watch's whole answer, or one
// it puts off, reads none. Each daemon's lines and their length are
// counted by its name, for the launcher's census, and begun again once
// said. While the launcher listens, as an opening is felt, each line's
// hearing is noted by its daemon, its parsing and comparing inside it, and
// not otherwise; and the daemons' lines share the thread then, one read
// behind a run at its most held with those read after it and heard in the order
// read, a turn apart while the share is spent, a going or an answer owed
// hearing those held at once, and one that throws holding none back. A
// going says the asks it left unanswered, said as let go where the
// shell let the connection go itself. A client holding its wire watches
// neither its socket nor its folder. A socket that refuses is tried again
// twice as late each time, a minute at most, counted again from its next
// answer; a name nothing listens behind says it was refused, and each
// try of it says it reached nothing, though it failed as the last did.
// Each step waits on what the client says, ten seconds unless it
// says it needs longer, and the whole run waits at most 110 s, so a slow
// run fails naming the step it was on and how long each before it took.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
// Its stand-ins are in modules/quickshell/tests/stand-ins. Long because
// its cases run in turn against one real people daemon and its stand-ins,
// each starting from the state the last left, so split apart each file
// would start the daemon and walk the client back to that state again.
import Quickshell
import Quickshell.Io
import QtQuick
import KeyTimes
import "Hearing.js" as Hearing

ShellRoot {
    id: root

    readonly property string runtime: Quickshell.env("XDG_RUNTIME_DIR")
    readonly property string ada: "person:ada@example.com"
    readonly property string grace: "person:grace@example.com"

    Daemon {
        id: people

        socket: `${root.runtime}/daemons/people.sock`
        kind: "person"
        onHeard: (changed, gone) => {
            root.peopleChanged = root.peopleChanged.concat(changed);
            root.peopleGone = root.peopleGone.concat(gone);
        }
        // Told by the people daemon's watch ahead, which tells Ada as she
        // was before it stopped, so her record held doesn't change: what
        // it tells is what says it was asked. Started again, it knows her
        // only once the source it asks ahead answers, so she comes as a
        // change of the watch rather than in its first answer.
        onTold: answer => {
            if (answer.id === "ahead" && (answer.records ?? answer.changed ?? [])
                .some(record => record?.key === root.ada))
                root.aheadTold += 1;
        }
    }
    property var peopleChanged: []
    property var peopleGone: []
    property int aheadTold: 0

    // Watching only those a source lists with nothing typed.
    Daemon {
        id: listed

        socket: `${root.runtime}/daemons/people.sock`
        kind: "person"
        watching: ({ listed: true })
    }

    // Let go by the shell with an ask in flight, as OnSelection lets its
    // connection go once nothing needs it, through a link of its own to the
    // people daemon's socket, so its going is said under its own name
    // (checks/shell.nix reads the log for it).
    Daemon {
        id: lettingGo

        socket: `${root.runtime}/daemons/letting-go.sock`
        kind: "person"
    }
    property bool letGo: false
    // A link to a name nothing listens behind: the check lays a plain file there.
    Daemon {
        id: refusing

        socket: `${root.runtime}/daemons/refusing.sock`
        kind: "person"
    }
    // What each of its tries said it failed with, in the order tried.
    property var unreachedSaid: []
    Connections {
        target: refusing

        function onUnreached(failed) {
            root.unreachedSaid = root.unreachedSaid.concat([failed]);
        }
    }
    // Whether the daemon's starting step has connected the let-go link again.
    property bool relinked: false
    // What its ask in flight was given as it went: undefined until then.
    property var letGoGiven: undefined

    // Letting what it held go while the daemon isn't answering.
    Daemon {
        id: forgetting

        socket: `${root.runtime}/daemons/people.sock`
        kind: "person"
        keptThroughGap: false
    }

    // Watching two kinds over one connection.
    Daemon {
        id: kinds

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: ["meeting", "mail"]
    }

    Process {
        id: kindsRunning

        command: [Quickshell.env("PYTHON"), Quickshell.env("KINDS"),
            `${root.runtime}/daemons/kinds.sock`]
    }

    // Watching sessions, told what differs, as mycelium's node tells it,
    // their presence asked deep, as hello offers it.
    Daemon {
        id: differing

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "session"
        changesDiffer: true
        watching: ({ deep: ["presence"] })
    }

    // Watching sessions told what differs, asking nothing deep.
    Daemon {
        id: flat

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "session"
        changesDiffer: true
    }

    // Watching a kind the node answers whole, which loses one in a gap.
    Daemon {
        id: whole

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "waiting"
        changesDiffer: true
        answersWhole: true
        onRevisionChanged: {
            if ("waiting:a" in held && "waiting:b" in held)
                root.heldBoth = true;
        }
        onHeard: (changed, gone) => {
            if (gone.includes("waiting:a"))
                root.wholeHeard = { changed: changed, gone: gone };
        }
    }
    property bool heldBoth: false
    property var wholeHeard: null

    // Watching two kinds of record, its answer the whole of one, as the passwords child's is of
    // its asks' rows and not of its entries, which it lists only once a manager is read.
    Daemon {
        id: wholeFor

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "lapsing"
        answersWholeFor: key => key === "lapsing:ask"
        onRevisionChanged: {
            if ("lapsing:ask" in held && "lapsing:entry" in held)
                root.heldLapsing = true;
        }
    }
    property bool heldLapsing: false

    // Watched again once it holds its one record, as each opening watches
    // again, and answered with the same record: the keys it hears after,
    // counted from the rewatch, or -1 before it.
    Daemon {
        id: rewatched

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "note"
        onHeard: (changed, gone) => {
            if (root.rewatchHeard >= 0)
                root.rewatchHeard += changed.length + gone.length;
        }
    }
    property int rewatchHeard: -1

    // Told records keyed by names every object inherits, as a node could
    // key one: each is held, not read as held already or set as the
    // map's prototype, then mended and let go as any other.
    Daemon {
        id: inheriting

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "inherited"
        changesDiffer: true
        watching: ({ deep: ["presence"] })
        onHeard: (changed, gone) => {
            root.inheritedChanged = root.inheritedChanged.concat(changed);
            root.inheritedGone = root.inheritedGone.concat(gone);
        }
    }
    // What it said changed, and what it let go: "constructor" alone, told
    // gone in the change, since its answer's gone "toString" was never
    // held, though a map that inherits reads it as held.
    property var inheritedChanged: []
    property var inheritedGone: []

    // Answered whole and watching a key ahead that its kind's whole answer never names, as a
    // place's ready rows watch a drawer served apart: watched again, as each opening watches.
    Daemon {
        id: wholeAhead

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "drawn"
        answersWhole: true
        ahead: ["drawn:apart"]
    }
    property bool wholeAheadRewatched: false

    // What a handler of its records reads as the time its line was heard,
    // for the watch's whole answer and the change told after it, and what
    // one it puts off reads, so the launcher times a change from its line,
    // never what an opening's watch catches up on, and never one told
    // later (Hearing.js).
    Daemon {
        id: marked

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "mark"
        onHeard: (changed, gone) => {
            if (marked.held["mark:one"]?.heard === 1) {
                root.wholeMarkedAt = Hearing.heardAt();
                return;
            }
            root.markedAt = Hearing.heardAt();
            root.markedBy = Hearing.heardBy();
            root.marks = root.marks.concat([root.markedAt]);
            root.markedThen = KeyTimes.now();
            Qt.callLater(() => root.markedLater = Hearing.heardAt());
            Qt.callLater(Hearing.putOff(root.carriedLater));
            Hearing.putOff(root.carriedAsk);
            if (root.askedFrom < 0)
                carrying.start();
        }
    }
    property real wholeMarkedAt: -1
    property real markedAt: -1
    property string markedBy: ""
    property real markedThen: -1
    property real markedLater: -1
    property var marks: []
    // What the census would say of the lines heard, taken once.
    property var heardSaid: null
    // The lines the people and kinds daemons' connections had heard then.
    property var heardLines: []

    // A tell put off carrying its line reads it, by Qt.callLater or a
    // Timer; and an ask sent from one is answered as from that line, not
    // from the answer's own, as the launcher times a change an answer
    // tells (Hearing.js, Daemon.qml's sent).
    readonly property var carriedLater: Hearing.carried(() => {
        root.markedCarried = Hearing.heardAt();
        root.carriedBy = Hearing.heardBy();
    })
    property real markedCarried: -1
    property string carriedBy: ""
    readonly property var carriedAsk: Hearing.carried(() => {
        root.askedFrom = Hearing.heardAt();
        marked.find({ ask: "get", kind: "mark", keys: ["mark:asked"] }, () => {
            root.askAnswered = Hearing.heardAt();
            root.askAnsweredBy = Hearing.heardBy();
            root.askAnsweredThen = KeyTimes.now();
        });
    })
    property real askedFrom: -1
    property string askAnsweredBy: ""
    property real askAnswered: -1
    property real askAnsweredThen: -1
    // Long enough that the answer's own line is read in a later
    // millisecond than the line that asked, so the two can't be confused.
    Timer {
        id: carrying

        interval: 20
        onTriggered: root.carriedAsk.tell()
    }

    // Not live, so watching only once it's refreshed, until answered.
    Daemon {
        id: refreshed

        socket: `${root.runtime}/daemons/people.sock`
        kind: "person"
        live: false
    }

    // What a paced watch waits on, as the launcher's next frame: drawn
    // only when a step says.
    QtObject {
        id: pacer

        property var queued: []

        function afterFrame(then) {
            queued = queued.concat([then]);
        }

        function drawn() {
            const due = queued;
            queued = [];
            for (const then of due)
                then();
        }
    }

    // Watching only once its frame is drawn.
    Daemon {
        id: paced

        socket: `${root.runtime}/daemons/people.sock`
        kind: "person"
        live: false
        paced: pacer
    }

    // Paced as a shut launcher's watch is, until the case opens it.
    property bool repacedShut: true
    Daemon {
        id: repaced

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "meeting"
        watching: root.repacedShut ? ({ every: 10000 }) : ({})
        paced: pacer
    }
    // The pace its record says its watch asked for, read as each step
    // polls, since what's held changes in place.
    function repacedSaid() {
        return repaced.held["meeting:one"]?.every;
    }

    // Watching a kind with no records.
    Daemon {
        id: none

        socket: `${root.runtime}/daemons/kinds.sock`
        kind: "verdict"
    }

    // Connected to nothing, and given its lines by the case that notes
    // their hearing, so no other case's daemon hears them.
    Daemon {
        id: unlinked

        command: ["noted-child"]
        kind: "row"
        connects: false
    }
    // What `unlinked` told of the lines the share's cases gave it, each by
    // what its record then held and when its line was marked as read; how
    // the share read by its figures alone; what was heard as the lines
    // were read, and the clock once they were; how many were still held
    // at the end of the turn each was heard in; what the opening noted;
    // how a going went, and what it and an answer owed gave their asks.
    // Each line told is charged `linesCharge` ms of the share by its
    // reader here, a run sixteen times its most, so the share is spent
    // however quick the builder and a case reads what is held, never how
    // long anything took.
    property var linesTold: []
    property string lineShare: ""
    property string linesAtOnce: ""
    property real linesRead: 0
    property var linesLeft: []
    property var linesNoted: []
    property real linesCharge: 0
    property string linesGoing: ""
    property string linesOwed: ""
    property string linesThrown: ""
    Connections {
        target: unlinked

        function onHeard(changed) {
            if (!changed.includes("row:p"))
                return;
            root.linesTold.push({ n: unlinked.held["row:p"]?.n, at: Hearing.heardAt() });
            Hearing.linesTook(root.linesCharge, KeyTimes.now());
            Qt.callLater(() => root.linesLeft.push(unlinked.linesHeld.length));
        }
    }
    function linesSaid(each) {
        for (const n of each)
            unlinked.said(`{"changed":[{"key":"row:p","n":${n}}]}`);
    }
    function linesStand() {
        return `${root.linesTold.map(told => told.n).join(" ")} heard, `
            + `${unlinked.linesHeld.length} held`;
    }
    // What a listener beside the opening's is noted, each line said by its
    // end: alone; begun before an opening listens and ended after it has;
    // begun and ended inside an opening's; one made before another ends; a
    // reader run as a handler tells, with no opening listening; and a flood.
    function besideHeard() {
        const ends = spans => spans.map(span => span.to).join();
        const lone = Hearing.besideBegun();
        Hearing.noted("hearing", "b", 1, 4);
        const alone = ends(Hearing.besideEnded(lone));
        Hearing.noted("hearing", "b", 5, 9);
        const quiet = Hearing.listening() ? "listening" : "quiet";
        const across = Hearing.besideBegun();
        Hearing.noted("hearing", "b", 10, 12);
        Hearing.listen(true);
        Hearing.noted("hearing", "b", 13, 15);
        const opening = ends(Hearing.listen(false));
        Hearing.noted("hearing", "b", 16, 18);
        const drawer = ends(Hearing.besideEnded(across));
        Hearing.listen(true);
        const within = Hearing.besideBegun();
        Hearing.noted("hearing", "b", 20, 22);
        const inside = ends(Hearing.besideEnded(within));
        Hearing.noted("hearing", "b", 23, 25);
        const whole = ends(Hearing.listen(false));
        const older = Hearing.besideBegun();
        const newer = Hearing.besideBegun();
        Hearing.besideEnded(older);
        const newest = Hearing.listening() ? "listens" : "ended";
        Hearing.besideEnded(newer);
        const telling = Hearing.besideBegun();
        const clock = { at: 30 };
        const ticked = () => {
            clock.at += 1;
            return clock.at;
        };
        Hearing.telling("b", ticked, () => Hearing.reader("reading", () => 0));
        const told = Hearing.besideEnded(telling)
            .map(span => `${span.name} ${span.from} to ${span.to}`).join();
        const flooded = Hearing.besideBegun();
        for (let at = 0; at < 512; at += 1)
            Hearing.noted("hearing", "b", 40 + at, 41 + at);
        const full = flooded.length;
        Hearing.noted("hearing", "b", 900, 901);
        const kept = `${full} of 512, ${Hearing.besideEnded(flooded).length} of 513`;
        return [`alone ${alone}, ${quiet}`, `opening ${opening}, drawer ${drawer}`,
            `inside ${inside}, opening ${whole}`,
            `newest ${newest}, then ${Hearing.listening() ? "one" : "none"}`,
            `told ${told}`, `kept ${kept}`];
    }

    // What is kept of late with nothing listening, on times given: a line's
    // whole hearing and a place's refresh that took a millisecond, by name,
    // never one that took less, and the last 32 alone.
    function latelyKept() {
        const said = spans => spans.filter(span => span.to <= 40)
            .map(span => `${span.name} ${span.from} to ${span.to}`).join(", ");
        Hearing.heardWhole("b", 5, 9);
        Hearing.heardWhole("b", 10, 10.4);
        Hearing.ranLately(() => "on changing", 12, 40);
        const few = said(Hearing.latelyRan());
        for (let at = 0; at < 40; at += 1)
            Hearing.heardWhole("c", 100 + 2 * at, 101 + 2 * at);
        const kept = Hearing.latelyRan();
        const oldest = Math.min(...kept.map(span => span.from));
        return `${few}; ${kept.length} kept from ${oldest}, `
            + (Hearing.listening() ? "listening" : "quiet");
    }

    // The spans Hearing noted of a line `unlinked` is given, while the
    // launcher listens or not; the listening is left off after.
    function notedOf(listens, line) {
        Hearing.listen(listens);
        unlinked.said(line);
        return Hearing.listen(false);
    }

    // The kinds a record says its watch asked for, as one line.
    function askedOf(key) {
        return JSON.stringify(kinds.held[key]?.asked ?? null);
    }

    readonly property string eli: "person:eli@example.com"
    readonly property string hal: "person:hal@example.com"
    readonly property string ivy: "person:ivy@example.com"

    Process {
        id: peopleRunning

        command: [Quickshell.env("PEOPLE"), `${root.runtime}/daemons/people.sock`,
            Quickshell.env("SOURCES")]
    }

    // The shell's inotify watches on the daemons' folder and its two
    // sockets, read from its own /proc as the shell's parent of the count,
    // since a watch held is a wake for every file written there.
    property int watches: -1
    Process {
        id: watchesCounted

        command: ["sh", "-c", `cd ${root.runtime}/daemons
            set -- $(stat -c %i . people.sock kinds.sock)
            grep -h '^inotify' /proc/$PPID/fdinfo/* \\
                | grep -c -w $(printf -- '-e ino:%x ' "$@")`]
        stdout: StdioCollector {
            onStreamFinished: root.watches = Number(text.trim())
        }
    }

    function fail(what) {
        // How often it backed off and whether its daemon runs say which of a
        // restart's tries a failing step was waiting on.
        console.warn(`FAIL ${what}: the people link ${people.state}`
            + `, backed off ${people.refusals} times`
            + `, its daemon ${peopleRunning.running ? "running" : "stopped"}`
            + `, held ${JSON.stringify(people.held)}`
            + `, listed ${Object.keys(listed.held).join(" ")}`
            + `, kinds ${JSON.stringify(kinds.held)}`
            + `, lapsing ${wholeFor.state} ${root.heldLapsing} ${JSON.stringify(wholeFor.held)}`
            + `, answered ${JSON.stringify(root.answered)}`
            + `, letting go ${lettingGo.state} ${root.letGo} ${JSON.stringify(root.letGoGiven)}`
            + ` awaiting ${Object.keys(lettingGo.awaited).length}`
            + `, relinked ${root.relinked}, the let-go link backed off ${lettingGo.refusals} times`
            + `, its tries ${root.failure(lettingGo.failedWith)}`
            + `, the census heard ${root.heardSaid} of ${root.heardLines.join(" and ")}`);
        Qt.exit(1);
    }

    // A link's last failure in words, by every code Qt documents for QLocalSocket's
    // LocalSocketError, so a FAIL line read from any step says it without Qt's enum beside it.
    // Only 2 is pinned against a real failure (the second step); the number is said beside the
    // words, so a word Quickshell's Socket gives another meaning to can still be read.
    function failure(code) {
        if (code === null)
            return "haven't failed since it last connected or was relinked, if it tried at all";
        const named = { "-1": "unknown", 0: "refused", 1: "closed by the daemon",
            2: "found nothing there", 3: "not allowed", 4: "out of resources",
            5: "timed out", 6: "too large a datagram", 7: "a connection error",
            10: "an operation the system can't do",
            19: "an operation its state doesn't allow" }[code];
        return `last failed with ${code}${named === undefined ? "" : `, ${named}`}`;
    }

    function heldWay(key) {
        return people.held[key]?.sources?.slack?.way ?? "";
    }

    // The steps in order, each with what it does and what it waits for.
    property int step: 0
    property int left: 0
    // When the step now waiting began, and how long each before it took, in seconds, so a run
    // stopped at 110 s says which step spent its time, not only which it stopped on.
    property real stepBegan: 0
    property var took: []

    // A step as a FAIL line names it, with what it shows of itself where it says, so a step that
    // fails and one the 110 s stop catches read alike.
    function stepSaid(now) {
        return now.shows ? `${now.what} (${now.shows()})` : now.what;
    }

    // How long the step waiting has taken, and each before it by its number, so a slow step reads
    // without counting the steps in the source; nothing before the first.
    function timesSaid() {
        const waited = `${Math.round((Date.now() - stepBegan) / 100) / 10} s into step`
            + ` ${step + 1} of ${steps.length}`;
        const before = took.map((seconds, at) => `${at + 1} ${seconds}`).join(", ");
        return before === "" ? waited : `${waited}, the steps before it taking ${before} s`;
    }
    property var answered: undefined
    property int aheadToldBefore: 0
    // The stages an ask answered in steps was given, in order.
    property var stepsHeard: []

    readonly property var steps: [
        {
            what: "no daemon is said as not answering",
            holds: () => people.state === "not answering" && !none.answered
        },
        {
            what: "a link to a socket's symlink with nothing behind it says it found nothing there",
            // The let-go link's socket is a symlink to the daemon's, not there yet, so each of
            // its tries fails with Qt's ServerNotFoundError, which Daemon.qml's serverNotFound
            // and its FAIL line's words take as 2.
            holds: () => lettingGo.failedWith === lettingGo.serverNotFound
        },
        {
            what: "a link to a name nothing listens behind says it was refused",
            // A connection to a plain file fails with Qt's ConnectionRefusedError, which
            // Daemon.qml's connectionRefused takes as 0.
            shows: () => `its tries ${root.failure(refusing.failedWith)}`,
            holds: () => refusing.failedWith === refusing.connectionRefused
        },
        {
            what: "each try of a link says it reached nothing, failing as the last did or not",
            // The second try comes two seconds after the first and fails the same way, so
            // what it last failed with doesn't change: only this tells one who waits on a
            // try that it has ended (Sessions.qml's ostiolesAsked).
            shows: () => `its tries said ${JSON.stringify(root.unreachedSaid)}`,
            // Let go once it holds: a link with no wire watches its name's folder, and the
            // last case here counts the watches the shell holds.
            holds: () => {
                const twice = root.unreachedSaid.length >= 2
                    && root.unreachedSaid.every(failed => failed === refusing.connectionRefused);
                if (twice)
                    refusing.connects = false;
                return twice;
            }
        },
        {
            what: "a get with no daemon is given none at once",
            run: () => people.get([root.ada], 1000, answer => {
                root.answered = answer;
            }),
            holds: () => root.answered === null
        },
        {
            what: "a daemon starting is connected to and says hello, naming its source",
            run: () => {
                peopleRunning.running = true;
            },
            // The let-go link shares this daemon's socket through a symlink,
            // whose target appearing its file watch may not see, and its own
            // tries end 14 s in, so a daemon slower than that to start on a
            // busy builder could leave it unconnected. Once the daemon
            // answers, the link is connected again here, once, and waited for
            // as long as a restart's from then, rather than what's left of this
            // step or inside the let-go step's ten seconds. Its tries count
            // afresh, as the file watch's do, so a refused relink is tried again
            // 2 s on rather than 16 s, and one finding no socket is tried again
            // at all, 2, 6 and 14 s on, each inside the 20 s it's given. What
            // its tries failed with counts afresh too, so a FAIL line names
            // only the relink's, and it's said gone once the relink connects.
            // Where the daemon starts within the link's own tries, the link
            // connects by itself after failing with 2 above, so its failure
            // still being there once it's connected would show Daemon.qml no
            // longer clears it. A run that relinks clears it here first, so
            // only the first path proves that.
            polls: 400,
            holds: () => {
                const answering = people.state === "answering" && "slack" in people.sources;
                if (answering && lettingGo.wire === null && !root.relinked) {
                    root.relinked = true;
                    root.left = 400;
                    lettingGo.refusals = 0;
                    lettingGo.failedWith = null;
                    lettingGo.connectAgain();
                }
                return answering && lettingGo.wire !== null && lettingGo.failedWith === null;
            }
        },
        {
            what: "a watch narrowed to those listed holds them alone",
            holds: () => root.eli in listed.held && !(root.hal in listed.held)
                && root.hal in people.held && root.ivy in people.held
                && root.hal in forgetting.held
                && Object.keys(refreshed.held).length === 0
        },
        {
            what: "one not live, refreshed, holds its kind and is watched no longer",
            run: () => refreshed.refresh(),
            holds: () => root.hal in refreshed.held && !refreshed.watched
        },
        {
            // A quarter second is time enough for the daemon to answer a
            // watch sent, so holding nothing then says none was sent.
            what: "one paced watches only once its frame is drawn",
            run: () => {
                paced.live = true;
            },
            holds: () => root.left <= 195 && pacer.queued.length === 1
                && Object.keys(paced.held).length === 0 && !paced.answeredThisWatch
        },
        {
            what: "a paced watch begun again before its frame is answered once it's drawn",
            run: () => {
                paced.live = false;
                paced.live = true;
                pacer.drawn();
            },
            holds: () => root.hal in paced.held && paced.answeredThisWatch
                && pacer.queued.length === 0
        },
        {
            what: "a search's answer is given to it and never held",
            run: () => {
                root.answered = undefined;
                listed.find({ ask: "search", kind: "person", words: "hal", limit: 5 },
                    answer => {
                        root.answered = answer;
                    });
            },
            holds: () => (root.answered?.records ?? []).some(record => record.key === root.hal)
                && !(root.hal in listed.held)
        },

        {
            what: "a key watched ahead comes to be held, asked ahead",
            run: () => {
                people.ahead = [root.ada];
            },
            holds: () => root.heldWay(root.ada) === "ahead"
        },
        {
            // The roster lets Ivy go once it's asked anything, as the ask
            // ahead for Ada asked it, and Slack's stand-in was never
            // asked of her.
            what: "one no source knows any more is let go, heard as gone",
            run: () => {
                root.peopleChanged = [];
            },
            holds: () => !(root.ivy in people.held) && root.peopleGone.includes(root.ivy)
                && !root.peopleChanged.includes(root.ivy)
        },
        {
            what: "a get is answered by its id, asked as a step-in",
            run: () => {
                root.answered = undefined;
                people.get([root.grace], 5000, answer => {
                    root.answered = answer;
                });
            },
            holds: () => root.answered?.records?.[0]?.key === root.grace
                && root.heldWay(root.grace) === "step"
        },
        {
            // The socket's own handler may say its going before
            // onConnectsChanged does: a going read from who called it was
            // said as one gone wrong (#6513's F1). Which runs first isn't
            // pinned here, since connectAgain sets the loader's `active`,
            // which drops its binding. This step only lets it go: what its
            // going said, and at what level, checks/shell.nix reads from the
            // log. It comes before the daemon stops, while the link holds
            // the connection the daemon's start waited for: after the restart,
            // when it connects again rests on its watch of a symlinked
            // socket or on its tries, which no step waits on. It asks for
            // Grace, whom the step before held as a step-in, since a get is
            // a step-in told to the daemon at once, and one for Ada would
            // turn the way she's held, which the next step reads.
            what: "a connection the shell lets go with an ask in flight goes, its ask given none",
            holds: () => {
                if (!root.letGo && lettingGo.wire !== null) {
                    lettingGo.get([root.grace], 5000, answer => {
                        root.letGoGiven = answer;
                    });
                    lettingGo.connects = false;
                    root.letGo = true;
                }
                return root.letGo && lettingGo.wire === null
                    && Object.keys(lettingGo.awaited).length === 0 && root.letGoGiven === null;
            }
        },
        {
            what: "the daemon stopping is said, and what was held stays unless let go",
            run: () => {
                root.aheadToldBefore = root.aheadTold;
                peopleRunning.running = false;
            },
            // Held only once the daemon has exited, not just closed its
            // socket: a start asked of a Process still reaping its last is
            // nothing, so on a loaded builder the next step started no
            // daemon and its clients found only the old socket refusing
            // (Y2YBTS, 2026-11-12).
            holds: () => people.state === "not answering" && root.heldWay(root.ada) === "ahead"
                && forgetting.state === "not answering"
                && Object.keys(forgetting.held).length === 0 && !peopleRunning.running
        },
        {
            what: "the daemon starting again is connected to, and asked ahead again",
            // A daemon run by hand, as here, is tried again 2, 4 and 8 s
            // after it went, about 14 s in all (Daemon.qml), so the step
            // waits 20 s rather than ten: on a loaded builder its start
            // missed the 6 s try and came at 14 (2026-11-12, twice).
            polls: 400,
            run: () => {
                peopleRunning.running = true;
            },
            holds: () => people.state === "answering"
                && root.aheadTold > root.aheadToldBefore
                && root.hal in forgetting.held
        },
        {
            what: "a client watching two kinds holds records of both",
            // Its stand-in starts only now, and a try refused while it binds
            // waits up to 16 s before the next (Daemon.qml's waitAfter), past
            // the usual 10 s, as it did on a busy builder (2026-11-13).
            polls: 500,
            run: () => {
                kindsRunning.running = true;
            },
            holds: () => root.askedOf("meeting:one") === '["meeting","mail"]'
                && root.askedOf("mail:one") === '["meeting","mail"]'
        },
        {
            what: "its watch ahead names both kinds too",
            run: () => {
                kinds.ahead = ["mail:two"];
            },
            holds: () => root.askedOf("mail:two") === '["meeting","mail"]'
        },
        {
            what: "its watch ahead emptied is unwatched before the next",
            run: () => {
                kinds.ahead = [];
                kinds.ahead = ["mail:three"];
            },
            holds: () => kinds.held["mail:three"]?.unwatched === 1
        },
        {
            what: "a change saying only what differs is laid over what's held",
            holds: () => differing.held["session:a"]?.state === "busy"
                && differing.held["session:a"]?.heard === 1
                && !("step" in differing.held["session:a"])
        },
        {
            what: "a field asked deep is mended with only what moved inside it",
            holds: () => JSON.stringify(differing.held["session:a"]?.presence)
                === '{"at":2,"cwd":"~/src/skiff"}'
        },
        {
            what: "a field not asked deep is replaced whole, though hello offers it",
            holds: () => JSON.stringify(flat.held["session:a"]?.presence) === '{"at":2}'
        },
        {
            what: "a kind with no records is known to hold none once answered",
            holds: () => none.answered && Object.keys(none.held).length === 0
        },
        {
            what: "a watch paced as a shut launcher's is asks for its pace",
            holds: () => root.repacedSaid() === 10000
        },
        {
            // Asked at once, its answer would land before the opening's
            // frame, which draws from what's held.
            what: "its pace lifted, as the launcher opens, it's asked again after the frame",
            run: () => {
                root.repacedShut = false;
            },
            holds: () => root.left <= 195 && pacer.queued.length === 1
                && root.repacedSaid() === 10000
        },
        {
            // Agents' top level stayed paced, told at most every ten
            // seconds with the launcher open, so a parked orchestrator
            // woken read as closed for seconds (2026-11-13).
            what: "and once that frame is drawn it's told unpaced",
            run: () => pacer.drawn(),
            holds: () => root.repacedSaid() === null && pacer.queued.length === 0
        },
        {
            what: "an ask answered in steps is given each, until one says it's done",
            run: () => {
                root.stepsHeard = [];
                kinds.ask({ ask: "steps" }, answer => {
                    root.stepsHeard = root.stepsHeard.concat([answer?.stage ?? "none"]);
                });
            },
            holds: () => root.stepsHeard.join(" ") === "joining gettingAddress online"
                && Object.keys(kinds.awaited).length === 0
        },
        {
            what: "a whole answer after a gap lets go what went in it, heard as gone",
            holds: () => root.heldBoth && whole.state === "answering"
                && "waiting:b" in whole.held && !("waiting:a" in whole.held)
                && JSON.stringify(root.wholeHeard)
                === '{"changed":[],"gone":["waiting:a"]}'
        },
        {
            what: "a whole answer of some of its records lets go only those that went",
            holds: () => root.heldLapsing && wholeFor.answeredThisWatch
                && "lapsing:entry" in wholeFor.held && !("lapsing:ask" in wholeFor.held)
        },
        {
            what: "a rewatch answered with the same records hears nothing",
            holds: () => {
                if (!("note:one" in rewatched.held))
                    return false;
                if (root.rewatchHeard < 0) {
                    root.rewatchHeard = 0;
                    rewatched.live = false;
                    rewatched.live = true;
                    return false;
                }
                return rewatched.answeredThisWatch && root.rewatchHeard === 0;
            }
        },
        {
            what: "a whole answer lets go nothing watched ahead",
            holds: () => {
                if (!("drawn:apart" in wholeAhead.held))
                    return false;
                if (!root.wholeAheadRewatched) {
                    root.wholeAheadRewatched = true;
                    wholeAhead.live = false;
                    wholeAhead.live = true;
                    return false;
                }
                return wholeAhead.answeredThisWatch && "drawn:one" in wholeAhead.held;
            }
        },
        {
            what: "records keyed as names every object inherits are held, mended and let go"
                + " as any other, and one keyed by a number is never held",
            holds: () => Object.keys(inheriting.held).join(" ") === "__proto__"
                && inheriting.held["__proto__"]?.heard === 2
                && inheriting.held["__proto__"]?.kind === "constructor"
                && root.inheritedChanged.join(" ") === "__proto__ constructor __proto__"
                && root.inheritedGone.join(" ") === "constructor",
            shows: () => `held ${JSON.stringify(inheriting.held)},`
                + ` changed ${JSON.stringify(root.inheritedChanged)},`
                + ` let go ${JSON.stringify(root.inheritedGone)}`
        },
        {
            what: "a handler of a change reads when its line was heard, one of a watch's"
                + " whole answer and one put off read none",
            holds: () => root.wholeMarkedAt === 0 && root.markedAt > 0 && root.markedAt <= root.markedThen
                && root.markedThen - root.markedAt < 1000 && root.markedLater === 0
                && Hearing.heardAt() === 0
        },
        {
            what: "one put off carrying its line reads it, and so does an ask's answer",
            holds: () => root.marks.includes(root.markedCarried)
                && root.marks.includes(root.askedFrom)
                && root.askAnswered === root.askedFrom
                && root.askAnsweredThen - root.askedFrom >= carrying.interval
                && Hearing.heardAt() === 0
        },
        {
            // Now is made from many daemons, and its changes said nothing of
            // whose lines set them going (2026-11-11, 20:10).
            what: "a line heard, one put off from it and an ask's answer each name its daemon",
            holds: () => root.markedBy === "kinds" && root.carriedBy === "kinds"
                && root.askAnsweredBy === "kinds" && Hearing.heardBy() === ""
        },
        {
            // The census says whose lines held the most, since parsing them
            // makes most of what Joel's shell makes (Hearing.js).
            what: "each daemon's lines and their length are counted by its name, the most"
                + " first, and the count begun again once said",
            holds: () => {
                // Taken once, since saying it begins the count again, with
                // the lines each daemon's connections heard at that moment,
                // so a line counted twice, or one connection's left out,
                // fails.
                const heardBy = daemons => daemons.reduce((sum, one) => sum + one.linesHeard, 0);
                if (root.heardSaid === null) {
                    root.heardLines = [heardBy([people, listed, forgetting, refreshed, paced]),
                        heardBy([kinds, differing, flat, whole, wholeFor, rewatched, wholeAhead,
                            inheriting, marked, repaced, none])];
                    root.heardSaid = Hearing.heardMost(99).said;
                }
                const peopleSaid = /(?:^|, )people ([0-9]+) lines?, ([0-9]+) characters/
                    .exec(root.heardSaid);
                const kindsSaid = /(?:^|, )kinds ([0-9]+) lines?, ([0-9]+) characters/
                    .exec(root.heardSaid);
                // Each line is a JSON message, more than ten characters.
                const counts = [peopleSaid, kindsSaid].every((found, at) => found !== null
                    && Number(found[1]) === root.heardLines[at] && Number(found[1]) >= 2
                    && Number(found[2]) > 10 * Number(found[1]));
                // Begun at a known time, so each window's minutes are exact,
                // and the second is counted from the first's end.
                const begun = Date.now();
                Hearing.heardMost(0, begun);
                Hearing.counted("b", 3000);
                Hearing.counted("b", 1000);
                Hearing.counted("a", 5000);
                Hearing.counted("c", 10);
                const most = Hearing.heardMost(2, begun + 2 * 60000);
                const after = Hearing.heardMost(9, begun + 5 * 60000);
                const run = "/run/user/1000";
                const names = [Hearing.nameOf(`${run}/daemons/machine.sock`, [], run),
                    Hearing.nameOf(`${run}/eero/socket`, [], run),
                    Hearing.nameOf(`${run}/mycelium/personal.sock`, [], run),
                    Hearing.nameOf(`${run}/clipboard-history.sock`, [], run),
                    Hearing.nameOf("/run/wifid/rows", [], run),
                    Hearing.nameOf("", ["/nix/store/x/bin/passwords-child"], run),
                    Hearing.nameOf("/elsewhere/x/y.sock", [], ""),
                    Hearing.nameOf("", [], run)].join(" ");
                return counts
                    && most.said === "a 1 line, 5000 characters, b 2 lines, 4000 characters"
                    && most.minutes === 2 && most.lines === 4 && most.characters === 9010
                    && after.said === "" && after.minutes === 3 && after.lines === 0
                    && names === "machine eero mycelium/personal clipboard-history wifid/rows"
                        + " passwords-child x/y a child";
            }
        },
        {
            // In 16 of Joel's 54 openings the thread ran 60 to 219 ms that
            // nothing named, and no line's hearing was timed (2026-12-04).
            // Only their order is read, never how long any took.
            what: "a line heard while the launcher listens is noted by its daemon, its parsing"
                + " and comparing inside its hearing, and one heard otherwise isn't",
            holds: () => {
                const quiet = root.notedOf(false, '{"changed":[{"key":"row:a","n":1}]}');
                const spans = root.notedOf(true, '{"changed":[{"key":"row:a","n":2}]}');
                const [parsing, comparing, hearing] = spans;
                // Told its times, it keeps them as given, and no more than
                // 512 a listening, so a daemon that floods can't grow it.
                Hearing.noted("hearing", "b", 1, 2);
                const unheard = Hearing.listen(true);
                for (let at = 0; at < 600; at += 1)
                    Hearing.noted("hearing", "b", 5 + at, 9 + at);
                const kept = Hearing.listen(false);
                return quiet.length === 0 && unlinked.held["row:a"]?.n === 2
                    && unheard.length === 0 && kept.length === 512 && JSON.stringify(kept[0])
                        === JSON.stringify({ name: "hearing a line from b", from: 5, to: 9 })
                    && spans.map(span => span.name).join(", ")
                        === "parsing a line from noted-child, comparing a line from noted-child,"
                            + " hearing a line from noted-child"
                    && hearing.from <= parsing.from && parsing.from <= parsing.to
                    && parsing.to <= comparing.from && comparing.from <= comparing.to
                    && comparing.to <= hearing.to && !Hearing.listening();
            },
            shows: () => `noted ${JSON.stringify(root.notedOf(true,
                '{"changed":[{"key":"row:a","n":3}]}').map(span => span.name))}`
        },
        {
            // Every daemon an opening wakes answers within a few ms of the
            // rest, and their lines ran back to back in one turn of the
            // shell's loop, 17 ms of it in Joel's opening of 22:52:33, 10
            // Dec 2026. Each line's reader here charges the share a run
            // sixteen times its most, so what is held is read, never how long
            // anything took.
            what: "while the launcher listens the daemons' lines share the thread with the"
                + " opening's own work: a line read once a run of either has taken its most is"
                + " held with those read after it until the thread has rested as long as the run"
                + " took, its wait said a tick at a time, each heard in the order read in a turn"
                + " of its own while the share is"
                + " spent, marked as heard from its reading and noted from its hearing, and none"
                + " waits while the launcher doesn't listen",
            run: () => {
                Hearing.listen(true);
                // Two lines heard back to back are one run: 5 then 3 ms
                // is 8, the most a run takes, and the thread rests from
                // it as long as it ran, to 116.
                const share = [Hearing.linesWait(100)];
                Hearing.linesTook(5, 105);
                share.push(Hearing.linesWait(105));
                Hearing.linesTook(3, 108);
                share.push(Hearing.linesWait(108), Hearing.linesWait(115.7),
                    Hearing.linesWait(116));
                // One line of 20 ms is never cut short, and is rested from
                // for 20, its wait said a tick at a time; 9 ms of the
                // opening's own work inside that rest ends it no sooner.
                Hearing.linesTook(20, 136);
                share.push(Hearing.linesWait(136));
                const charged = [Hearing.workTook(137, 146)];
                share.push(Hearing.linesWait(146), Hearing.linesWait(156));
                // Two short pieces with the loop let round between them,
                // 2 ms apart here, are two runs, and neither is rested from;
                // a third begun half a ms after the second joins its run.
                Hearing.linesTook(5, 161);
                Hearing.linesTook(5, 168);
                share.push(Hearing.linesWait(168));
                Hearing.linesTook(5, 173.5);
                share.push(Hearing.linesWait(173.5));
                // The opening's own work is a run too: 9 ms of it, and a
                // line read behind it rests as long. After 4 ms of it, a
                // line of 4 begun a whole ms later is a run of its own,
                // and one heard straight after that makes a run of 8.
                charged.push(Hearing.workTook(200, 209));
                share.push(Hearing.linesWait(209), Hearing.linesWait(218));
                charged.push(Hearing.workTook(300, 304));
                Hearing.linesTook(4, 309);
                share.push(Hearing.linesWait(309));
                Hearing.linesTook(4, 313);
                share.push(Hearing.linesWait(313));
                // Not listening, none waits, asked while a rest would be
                // owed, and the opening's work is charged nothing.
                Hearing.listen(false);
                share.push(Hearing.linesWait(314));
                Hearing.linesTook(99, 500);
                share.push(Hearing.linesWait(501));
                charged.push(Hearing.workTook(501, 510));
                // Listening again begins the share anew: no rest is owed
                // from before, asked inside it, and no run is joined.
                Hearing.listen(true);
                share.push(Hearing.linesWait(511));
                Hearing.listen(false);
                Hearing.linesTook(7, 607);
                Hearing.listen(true);
                Hearing.linesTook(1, 608);
                share.push(Hearing.linesWait(608));
                root.lineShare = `${share.join(" ")}; work charged ${charged.join(" ")}`;
                Hearing.listen(true);
                root.linesCharge = 128;
                root.linesTold = [];
                root.linesLeft = [];
                root.linesSaid([11, 12, 13]);
                root.linesRead = KeyTimes.now();
                root.linesAtOnce = root.linesStand();
            },
            holds: () => {
                if (unlinked.linesHeld.length > 0 || root.linesLeft.length < 3)
                    return false;
                if (root.linesCharge > 0)
                    root.linesNoted = Hearing.listen(false)
                        .filter(span => span.name === "hearing a line from noted-child");
                root.linesCharge = 0;
                const noted = root.linesNoted;
                return root.lineShare === "0 0 8 1 0 16 10 0 0 10 9 0 0 8 0 0 0 0; work charged "
                    + "true true true false"
                    && root.linesAtOnce === "11 heard, 2 held"
                    && root.linesTold.map(told => told.n).join(" ") === "11 12 13"
                    && root.linesLeft.join(" ") === "2 1 0"
                    && root.linesTold.every(told => told.at > 0 && told.at <= root.linesRead)
                    && noted.length === 3 && noted[0].from <= root.linesRead
                    && noted[1].from >= root.linesRead && noted[2].from >= noted[1].to;
            },
            shows: () => `its share read ${root.lineShare}; at once ${root.linesAtOnce}; told `
                + `${JSON.stringify(root.linesTold)}, all read by ${root.linesRead}; left held `
                + `as each turn ended ${root.linesLeft.join(" ")}; noted `
                + `${JSON.stringify(root.linesNoted)}; ${unlinked.linesHeld.length} still held`
        },
        {
            // An ask's answer read and held is heard by the going before
            // the asks are given none, so it reaches its ask.
            what: "a line read while another is held waits behind it though the share has room"
                + " again, and a going hears those held at once, in the order read, an answer"
                + " among them given to its ask",
            holds: () => {
                Hearing.listen(true);
                root.linesCharge = 128;
                root.linesTold = [];
                root.linesSaid([21, 22]);
                // The share begins anew, as at the next opening, with one held.
                Hearing.listen(true);
                root.linesSaid([23]);
                unlinked.said('{"id":"ask-9"}');
                const before = root.linesStand();
                let gave = "nothing";
                unlinked.awaited = {
                    "ask-9": answer => {
                        gave = answer === null ? "none" : `its answer after ${root.linesStand()}`;
                    }
                };
                unlinked.gone();
                root.linesGoing = `${before}; gone, ${root.linesStand()}, its ask given ${gave}`;
                root.linesCharge = 0;
                Hearing.listen(false);
                return root.linesGoing === "21 heard, 3 held; gone, 21 22 23 heard, 0 held, its ask"
                    + " given its answer after 21 22 23 heard, 0 held";
            },
            shows: () => root.linesGoing
        },
        {
            // A key typed as the launcher opens is held 8 ms for its
            // answers, so an answer is never held behind the share.
            what: "a connection owed an answer hears it as it's read though the share is spent,"
                + " the lines it held heard first",
            holds: () => {
                Hearing.listen(true);
                root.linesCharge = 128;
                root.linesTold = [];
                root.linesSaid([31, 32]);
                const before = root.linesStand();
                let gave = "nothing";
                unlinked.awaited = {
                    "ask-7": answer => {
                        gave = answer === null ? "none" : `its answer after ${root.linesStand()}`;
                    }
                };
                unlinked.said('{"id":"ask-7"}');
                root.linesOwed = `${before}; its ask given ${gave}`;
                unlinked.awaited = {};
                root.linesCharge = 0;
                Hearing.listen(false);
                return root.linesOwed
                    === "31 heard, 1 held; its ask given its answer after 31 32 heard, 0 held";
            },
            shows: () => root.linesOwed
        },
        {
            // The timer has ended by the time a held line is heard, so one
            // that threw left those behind it held until the daemon spoke
            // again. Listening ends with two held, as an opening's does
            // whatever a connection holds.
            what: "a held line whose hearing throws holds back none behind it, and those held"
                + " as the launcher stops listening are heard still",
            run: () => {
                Hearing.listen(true);
                root.linesCharge = 128;
                root.linesTold = [];
                root.linesSaid([41]);
                unlinked.said('{"changed":5}');
                root.linesSaid([43]);
                root.linesThrown = root.linesStand();
                root.linesCharge = 0;
                Hearing.listen(false);
            },
            holds: () => unlinked.linesHeld.length === 0
                && `${root.linesThrown}; then ${root.linesStand()}`
                    === "41 heard, 2 held; then 41 43 heard, 0 held",
            shows: () => `${root.linesThrown}; then ${root.linesStand()}`
        },
        {
            // Joel's Super+N stalled 61, 80 and 161 ms "hearing a line from
            // notices" (2026-12-05), which four connections were, and no
            // part of what the line's reader did was named under it.
            // And "hearing a line from mycelium/work" led the longest stall
            // of 5 of his 7 openings on 2026-12-08, which eleven connections
            // were, none watching a place.
            what: "a connection watching a place notes its lines by the place too, one that"
                + " watches none by who reads it, and what a reader says it did with one,"
                + " only while the launcher listens",
            holds: () => {
                const unfelt = unlinked.noting();
                unlinked.watching = { place: "notices-desktop" };
                const heard = root.notedOf(true, '{"changed":[{"key":"row:a","n":4}]}');
                // Begun unfelt and ended felt, a part is no span: one from
                // -1 would be given the whole of a stall nothing named.
                Hearing.listen(true);
                unlinked.noted("keeping", unfelt);
                unlinked.noted("keeping", unlinked.noting());
                const spans = Hearing.listen(false);
                unlinked.watching = ({});
                unlinked.readBy = "sessions";
                const read = root.notedOf(true, '{"changed":[{"key":"row:a","n":6}]}');
                unlinked.readBy = "";
                const by = "a line from noted-child for notices-desktop";
                return unfelt === -1 && Hearing.notedAs("b", {}) === "b"
                    && Hearing.notedAs("b", { place: "a\nb\u001b[c" }) === "b for ab[c"
                    && Hearing.notedAs("b", {}, "se\nssions") === "b for sessions"
                    && Hearing.notedAs("b", { place: "a" }, "sessions") === "b for a"
                    && read.map(span => span.name).join(", ") === ["parsing", "comparing",
                        "hearing"].map(what => `${what} a line from noted-child for sessions`)
                        .join(", ")
                    && unlinked.heardAs === "noted-child"
                    && heard.map(span => span.name).join(", ")
                        === `parsing ${by}, comparing ${by}, hearing ${by}`
                    && spans.map(span => span.name).join(", ") === `keeping ${by}`;
            },
            shows: () => {
                unlinked.watching = { place: "notices-desktop" };
                const heard = root.notedOf(true, '{"changed":[{"key":"row:a","n":5}]}');
                unlinked.watching = ({});
                unlinked.readBy = "sessions";
                const read = root.notedOf(true, '{"changed":[{"key":"row:a","n":7}]}');
                unlinked.readBy = "";
                return `unfelt ${unlinked.noting()}, named ${Hearing.notedAs("b", {
                    place: "a\nb"
                })}, by who reads it ${Hearing.notedAs("b", {}, "sessions")}, heard ${
                    JSON.stringify(heard.map(span => span.name))}, read ${
                    JSON.stringify(read.map(span => span.name))}`;
            }
        },
        {
            // A drawer waiting on its frame says what ran meanwhile, the
            // daemons' lines among it (Launcher.qml's drawerFraming), and may
            // wait while an opening is felt or with none.
            what: "a listener beside the opening's is noted the lines heard while it"
                + " listens, with none listening or an opening's begun or ended inside it,"
                + " each keeping its own, only the newest drawer's listens, a reader told"
                + " with it alone listening is named, and it keeps its 512th line and not"
                + " its 513th",
            holds: () => root.besideHeard().join("; ") === "alone 4, quiet; opening 15,"
                + " drawer 12,15,18; inside 22, opening 22,25; newest listens, then none;"
                + " told reading a line from b 31 to 32; kept 512 of 512, 512 of 513",
            shows: () => `heard ${root.besideHeard().join("; ")}`
        },
        {
            // A key that waits to be heard waits behind work begun before
            // anything listened for it: 18 of Joel's 38 drawers past the bar
            // on 16 Dec 2026 spent most of their time before they were
            // followed, and no line said what the thread ran then.
            what: "a line's whole hearing and a place's refresh are kept of late with"
                + " nothing listening, each that took a millisecond and the last 32 alone",
            holds: () => root.latelyKept() === "hearing a line from b 5 to 9,"
                + " on changing 12 to 40; 32 kept from 116, quiet",
            shows: () => `kept ${root.latelyKept()}`
        },
        {
            // Joel's Super+N stalled 34 to 139 ms "keeping a line from
            // notices" (2026-12-05): setting what the line kept runs seven
            // readers and what reads them, and the line named none. On a
            // clock that counts its reads, so no time is judged.
            what: "a reader run as a handler sets what its line kept notes its own part"
                + " under the line, named once its end is read, one telling inside another"
                + " leaving that one telling, and none reads a clock or names a part unless"
                + " an opening listens and a handler tells",
            holds: () => {
                const counted = { reads: 0, named: 0, namedAt: [] };
                const clock = () => {
                    counted.reads += 1;
                    return counted.reads;
                };
                const reader = () => {
                    const from = Hearing.reading();
                    Hearing.read(() => {
                        counted.named += 1;
                        counted.namedAt.push(counted.reads);
                        return "reading after";
                    }, from);
                    return from;
                };
                const began = [];
                // How many readers asked is told whether or not one listens.
                const asked = [Hearing.telling("b", clock, () => began.push(reader())),
                    Hearing.telling("b", clock, () => undefined)];
                const unfelt = [began[0], counted.reads, counted.named];
                Hearing.listen(true);
                asked.push(Hearing.telling("b", clock, () => began.push(reader())));
                // Outside a handler's telling a reader notes nothing, and
                // one that threw leaves none telling.
                began.push(reader());
                try {
                    Hearing.telling("b", clock, () => {
                        throw new Error("a reader threw");
                    });
                } catch (thrown) {
                    began.push(String(thrown.message));
                }
                began.push(Hearing.reading());
                // A connection tells by the name its lines are noted
                // under, its place too, on the shell's clock.
                unlinked.watching = { place: "notices-desktop" };
                asked.push(unlinked.telling(() => reader()));
                unlinked.watching = ({});
                const spans = Hearing.listen(false);
                const flat = [counted.reads, counted.named, counted.namedAt[0]];
                // A reader that tells another daemon's readers leaves its
                // own line telling: the reader after it is still counted,
                // and named under the outer line, not the inner or none.
                // Two ask before the inner one's reader, so a count the
                // inner left behind isn't the one the outer stood at.
                Hearing.listen(true);
                const inner = [];
                const outer = Hearing.telling("b", clock, () => {
                    reader();
                    reader();
                    inner.push(Hearing.telling("c", clock, () => reader()));
                    reader();
                });
                const nested = Hearing.listen(false).map(span => span.name.slice(-1)).join("");
                // A name is made once the reader's end is read, the
                // clock's second read here, so one that counts what it
                // read over is no part of what it names.
                return JSON.stringify([unfelt, began, flat, spans[0], spans.length, asked])
                    === JSON.stringify([[-1, 0, 0], [-1, 1, -1, "a reader threw", -1], [2, 2, 2],
                        { name: "reading after a line from b", from: 1, to: 2 }, 2, [1, 0, 1, 1]])
                    && spans[1].name
                        === "reading after a line from noted-child for notices-desktop"
                    && spans[1].to >= spans[1].from
                    && JSON.stringify([outer, inner, nested]) === '[3,[1],"bbcb"]';
            },
            shows: () => {
                Hearing.listen(true);
                Hearing.telling("b", () => 1, () => Hearing.read(() => "reading after",
                    Hearing.reading()));
                unlinked.telling(() => Hearing.read(() => "reading after", Hearing.reading()));
                const tells = [];
                tells.push(Hearing.telling("b", () => 1, () => {
                    Hearing.reading();
                    tells.push(Hearing.telling("c", () => 1, () => Hearing.reading()));
                    Hearing.read(() => "reading after", Hearing.reading());
                }));
                return `noted ${JSON.stringify(Hearing.listen(false))}, asked ${tells}`;
            }
        },
        {
            // A binding on what a line kept wraps its work in reader, as
            // Now's rows do (launcher/Now.qml). On a clock that counts
            // its reads, so no time is judged.
            what: "a reader gives what its work gave, counts as one asked, notes the work"
                + " inside its span only where an opening listens, and notes one that threw",
            holds: () => {
                const counted = { reads: 0, workedAt: [] };
                const clock = () => {
                    counted.reads += 1;
                    return counted.reads;
                };
                const work = () => {
                    counted.workedAt.push(counted.reads);
                    return "made";
                };
                const gave = [];
                const asked = [Hearing.telling("b", clock,
                    () => gave.push(Hearing.reader("rows after", work)))];
                const unfelt = counted.reads;
                Hearing.listen(true);
                asked.push(Hearing.telling("b", clock,
                    () => gave.push(Hearing.reader("rows after", work))));
                try {
                    Hearing.telling("b", clock, () => Hearing.reader("thrown after", () => {
                        throw new Error("the work threw");
                    }));
                } catch (thrown) {
                    gave.push(String(thrown.message));
                }
                const spans = Hearing.listen(false);
                return JSON.stringify([gave, asked, unfelt, counted.workedAt, spans])
                    === JSON.stringify([["made", "made", "the work threw"], [1, 1], 0, [0, 1],
                        [{ name: "rows after a line from b", from: 1, to: 2 },
                            { name: "thrown after a line from b", from: 3, to: 4 }]]);
            },
            shows: () => {
                Hearing.listen(true);
                const gave = [];
                const asked = Hearing.telling("b", () => 1,
                    () => gave.push(Hearing.reader("rows after", () => "made")));
                return `gave ${gave}, asked ${asked}, noted ${
                    JSON.stringify(Hearing.listen(false))}`;
            }
        },
        {
            // A connection the shell let go itself, as OnSelection's does
            // once nothing needs it, was said as one gone wrong (#6287's
            // F31), so a journal read for a daemon's faults found ones
            // nobody had.
            what: "a going says its asks unanswered, as let go where the shell let"
                + " the connection go, and nothing where none was",
            holds: () => {
                const ids = Array.from({ length: 9 }, (_, at) => String(at + 1));
                return Hearing.goneSaid("people", ["7"], false)
                        === "people: the connection went with 1 ask unanswered: 7"
                    && Hearing.goneSaid("people", ids, false)
                        === "people: the connection went with 9 asks unanswered:"
                            + " 1, 2, 3, 4, 5, 6, 7, 8"
                    && Hearing.goneSaid("people", ["7", "8"], true)
                        === "people: let its connection go with 2 asks unanswered: 7, 8"
                    && Hearing.goneSaid("people", [], false) === ""
                    && Hearing.goneSaid("people", [], true) === "";
            }
        },
        {
            what: "a client holding its wire watches neither its socket nor its folder",
            holds: () => {
                if (!watchesCounted.running)
                    watchesCounted.running = true;
                return root.watches === 0;
            }
        },
        {
            what: "a socket that refuses is tried twice as late each time, a minute at most",
            holds: () => typeof people.waitAfter === "function"
                && [0, 1, 2, 5, 9].map(n => people.waitAfter(n)).join(" ")
                    === "2000 4000 8000 60000 60000"
                && people.refusals === 0
        }
    ]

    function begin() {
        const now = steps[step];
        // Ten seconds a step, or as many polls as a step says it may need.
        left = now.polls ?? 200;
        stepBegan = Date.now();
        if (now.run)
            now.run();
        waiting.start();
    }

    Timer {
        id: waiting

        interval: 50
        repeat: true
        onTriggered: {
            const now = root.steps[root.step];
            if (now.holds()) {
                stop();
                root.took = [...root.took, Math.round((Date.now() - root.stepBegan) / 100) / 10];
                root.step += 1;
                if (root.step === root.steps.length) {
                    peopleRunning.running = false;
                    kindsRunning.running = false;
                    Qt.callLater(() => Qt.exit(0));
                } else {
                    root.begin();
                }
            } else {
                root.left -= 1;
                if (root.left === 0) {
                    stop();
                    root.fail(root.stepSaid(now));
                }
            }
        }
    }

    // The whole run ends here, short of the check's 150 s timeout, so a run slowed past it
    // fails with its FAIL line, naming the step it was on, rather than killed with none. This
    // counts from the file loading, the timeout from the shell starting, so the 40 s between
    // are the shell's own start as well as the FAIL line's. A hang that stops the shell's
    // event loop fires no timer, so it's still killed at 150 s with no FAIL line.
    Timer {
        running: true
        interval: 110000
        onTriggered: {
            waiting.stop();
            const now = root.steps[root.step];
            root.fail(now === undefined ? "its end, still waiting at 110 s"
                : `${root.stepSaid(now)}, still waiting at 110 s, ${root.timesSaid()}`);
        }
    }

    Component.onCompleted: begin()
}
