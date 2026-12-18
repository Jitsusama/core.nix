pragma ComponentBehavior: Bound
// Drives pi's sessions (modules/quickshell/Sessions.qml) through Quickshell
// itself, with the machine's mycelium node stood in for over the daemon
// interface it speaks, the windows daemon told as its watch is, and niri,
// kitty's kitten and the notices stood in too, over what sessions-state.sh lays out. The sessions are the
// node's and nothing else's: a node not listening as the shell starts, as
// when a switch restarts it, is said as not answering, with no session
// guessed in its place, and is watched once it listens. Every window niri
// shows carries the same title, so nothing can be found by one. A
// session's window is the one niri lists by the app id the node says its
// window was opened with, or for one opened without, through the kitty its
// record's terminal names, by kitty's own list of its several windows. Go
// To focuses that window, or asks kitty when niri's isn't known. One the
// node says is parked is held apart from those running, and one it says
// closed apart again, however each record reads; Wake, or talking to one
// parked, asks the node, which wakes it. What an earlier boot's end took away is
// offered as the agents daemon serves it, stood in for too, one that ran
// hosted among it, whose host brings it back, so asking reopens no pi for
// it (modules/quickshell/tests/sessions-hosted-reopen.qml), the rest reopened
// held in its own folder, one pi never saved started under its own id with its
// quest, and Reopen Them All reopens even when niri never answers its ask
// for the screens, counting the lists given before it does as one walk,
// and by the daemon's places when given none; what
// another machine carried here, or pi's host gave back, is offered after
// it; forgetting one and putting the last boot off are asked of the
// daemon; and a window it had joined to a session another machine holds
// is joined again by its words, once, each join said to the daemon and one
// whose words ended badly by themselves said as shut under it; a closed session
// resumes in its own folder, and one whose folder is gone opens nowhere
// but its quest's start folder, never the home folder. What the node tells
// of sessions on the realm's other machines is held too: each says its
// machine, after this machine's; Go To joins one by the words its node
// gives; one out of reach stays, saying so, and isn't joined; one pi's
// host runs with no window is said and never opened; one the node says
// nothing of how it stands is passed over; and a steer to one is asked
// of the node, its refusal said. One the node says is gone goes; a
// change saying only what differs keeps the rest of what the node said,
// and one to a running session tells nothing of the parked or closed;
// the one whose window the windows daemon says was used last goes first,
// and a window retitled makes no session's window again;
// one the node says has ended goes; and a node lost leaves what it said
// shown. It exits 0 once every case holds, and otherwise 1, saying which
// didn't. Long because each stage hears what the one before set going,
// over one shell's sessions and the stand-ins for the node and the agents
// daemon, so split, each part would lay all of it out again.
// Its stand-ins are in modules/quickshell/tests/stand-ins.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Hearing.js" as Hearing
import "Reopening.js" as Reopening
import "SessionWindows.js" as SessionWindows
import "WantsLeft.js" as WantsLeft

ShellRoot {
    id: root

    readonly property string state: Quickshell.env("XDG_STATE_HOME")
    property string stage: "unanswered"
    // Whether his keys have been still an hour, as the shell binds it from Still.qml
    // (shell.qml): so from this run's start, and a case sets it as it needs.
    property bool keysStill: true
    Binding {
        target: Sessions
        property: "stillAnHour"
        value: root.keysStill
    }

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    function addresses() {
        return Sessions.running.map(session => session.address).sort().join(" ");
    }

    function find(address) {
        return Sessions.running.find(session => session.address === address);
    }

    // How often what reads parked and closed sessions was told they moved,
    // so a change to a running one alone is seen to tell neither.
    property var retold: ({ parked: 0, closed: 0 })
    property var retoldBefore: null

    // Each session Sessions said Joel was at, in order.
    property var visits: []
    // Each address a steer's refusal was said of, in order.
    property var unsteeredAt: []
    Connections {
        target: Sessions
        function onVisited(address) {
            root.visits = root.visits.concat([address]);
        }
        function onRunningChanged() {
            Qt.callLater(root.check);
        }
        // A change laid on the lists in place makes none of them again,
        // so the stage waiting on it is looked at as it's counted.
        function onStirsChanged() {
            Qt.callLater(root.check);
        }
        function onParkedChanged() {
            root.retold.parked += 1;
            Qt.callLater(root.check);
        }
        function onClosedChanged() {
            root.retold.closed += 1;
        }
        function onToReopenChanged() {
            Qt.callLater(root.check);
        }
        function onKeptPlacesChanged() {
            Qt.callLater(root.check);
        }
    }

    Connections {
        target: Sessions.node
        function onStateChanged() {
            Qt.callLater(root.check);
        }
    }

    function parkedAs() {
        return Sessions.parked.map(session => session.address).sort().join(" ");
    }

    // Reopen Them All opens each on a timer of its own, which nothing else
    // here hears.
    Connections {
        target: Niri
        function onSpawnsChanged() {
            Qt.callLater(root.check);
        }
    }

    // The calls program, stood in (Sessions.asksCalls): it says no call is
    // on, at once, but while a case keeps its asks here to answer each as
    // it chooses (bellIsHeldOnACall).
    property var callAsks: null
    function callsStoodIn(command, then) {
        if (root.callAsks === null)
            then(1);
        else
            root.callAsks.push({ command: command.join(" "), then: then });
        return null;
    }

    Component.onCompleted: {
        Sessions.asksCalls = root.callsStoodIn;
        Qt.callLater(check);
    }

    // A window as the windows daemon serves it (modules/windows), with only
    // what Sessions reads of it, and the title a row would say.
    function windowRecord(id, pid, opened, fields) {
        return Object.assign({ key: `window:${id}`, id, pid, opened,
            title: "\u03c0 - Lighthouse", workspace: null, column: null, down: null, order: 0 },
            fields ?? {});
    }
    // Tells Sessions' watch of the windows daemon, as the daemon does: its
    // whole answer, or a change.
    function windowsTell(said) {
        Sessions.windowsFrom.said(JSON.stringify(Object.assign({ id: "all" }, said)));
    }
    // How often Sessions made its windows by process and app id again.
    property int windowsMade: 0
    Connections {
        target: Sessions
        function onNiriWindowsChanged() {
            root.windowsMade += 1;
        }
    }

    function check() {
        try {
            if (stage === "unanswered")
                unanswered();
            else if (stage === "listed")
                listed();
            else if (stage === "reopening")
                reopening();
            else if (stage === "forgetting")
                forgetting();
            else if (stage === "unheard")
                unheard();
            else if (stage === "forgotten")
                forgotten();
            else if (stage === "differing")
                differing();
            else if (stage === "resting")
                resting();
            else if (stage === "ended")
                ended();
            else if (stage === "shut")
                shut();
            else if (stage === "cut")
                cut();
            else if (stage === "lost")
                lost();
        } catch (error) {
            fail(error.message);
        }
    }

    // With the node not listening, it's said so, and no session is
    // guessed from a folder or a process; then it listens.
    function unanswered() {
        if (Sessions.node?.state !== "not answering")
            return;
        expect("no session while the node doesn't answer", addresses() === "", addresses());
        // The same three windows niri's stand-in lists (checks.nix), and
        // the one a parked session's holder keeps. Older windows of
        // another kitty were opened with the same app ids, as old spawns
        // share small numbers (2QZBX9, 2026-11-11), and are neither's.
        windowsTell({ records: [windowRecord(10, 500, "kitty"), windowRecord(20, 600, "kitty"),
            windowRecord(17, 900, "pi-session.7", { workspace: 11, column: 1, down: 1 }),
            windowRecord(18, 900, "pi-spawned.9", { workspace: 11, column: 2, down: 1 }),
            windowRecord(21, 600, "pi-session.7", { workspace: 3, column: 2, down: 1 }),
            windowRecord(22, 800, "pi-spawned.9", { workspace: 5, column: 1, down: 1 }),
            windowRecord(23, 950, "kitty", { workspace: 8, column: 3, down: 1 })] });
        stage = "listed";
        node.active = true;
    }

    // Waits until every running session is listed, the one in a kitty
    // drawing two windows found by its window's app id.
    function listed() {
        const other = find("OTHER2");
        if (addresses() !== "FARAWY LIVE01 NOWIN6 OTHER2 OUTRCH OUTSHW" || !other
            || !other.window
            || Sessions.toReopen.length === 0 || Sessions.keptPlaces["s-moving"] === undefined
            || !markAnswered)
            return;
        const live = find("LIVE01");
        expect("a kitty with one window has it", live.window && live.window.id === 10,
            JSON.stringify(live.window));
        // The bell rings for what the daemon says rings, known as it says,
        // whatever each one's presence holds, of those Joel can act on: OUTRCH's
        // rings, but its machine is out of reach, so a press or an answer would go nowhere.
        expect("only a want the daemon says rings stops its session",
            Sessions.stopped.map(session => session.address).join(" ") === "LIVE01",
            Sessions.stopped.map(session => session.address).join(" "));
        // One whose want he put off waits on him no longer, though it asks.
        expect("a want the daemon says is put off leaves what waits on Joel",
            JSON.stringify(Sessions.putOff) === '{"NOWIN6":true}'
                && Sessions.asks(find("NOWIN6"))
                && !Sessions.wanting.some(session => session.address === "NOWIN6"),
            JSON.stringify([Sessions.putOff, Sessions.wanting.map(session => session.address)]));
        // One he can't join from here waits on nobody here, though it asks: a press on it went
        // nowhere (Waiting.js's reachable).
        expect("a want from a session Joel can't join leaves what waits on him",
            Sessions.asks(find("OUTRCH"))
                && !Sessions.wanting.some(session => session.address === "OUTRCH"),
            JSON.stringify(Sessions.wanting.map(session => session.address)));
        // Left off what waits on him is the one that only shows him something: the other's
        // ask stands there as a row of its record (outOfReachAskStands), off the bell alone.
        expect("each want left off is named for the journal, and none whose ask stands",
            Sessions.unreached === "OUTSHW", Sessions.unreached);
        // Its machine was marked out of reach long before the clock read as the records came, so
        // it rode nothing above. Weighed 59 s after its mark, as a link being made again is, it
        // keeps its place in what waits on him and is named as left off no longer, though it
        // rings nothing; weighed 61 s after, it has left as before. The clock is given.
        const markedAt = find("OUTRCH").presence.unreachableSince;
        // The instant they're weighed at was read as their marks were first heard, and the
        // words that join one in reach were kept by its address, none for one marked, with
        // when each in reach was heard so, by the clock as its records came.
        expect("the marks heard are kept, the clock read as they came, and the words that join",
            Sessions.redialNow > 0 && Sessions.redialMarks
                === `r-out@${markedAt} r-shw@${markedAt}`
                && JSON.stringify(Sessions.joinedBy.held) === '{"FARAWY":"mycelium attach r-far"}'
                && Number.isInteger(Sessions.joinedBy.reached.FARAWY)
                && Math.abs(Date.now() - Sessions.joinedBy.reached.FARAWY) < 600000
                && Sessions.joinedBy.reached.OUTRCH === undefined,
            JSON.stringify([Sessions.redialNow, Sessions.redialMarks, Sessions.joinedBy]));
        // One with no window, kitty or answers rides only by the words that joined it before
        // its mark; one whose want only shows him something rides nothing, though words
        // that joined it are kept.
        const ghost = Object.assign({}, find("OUTRCH"), { address: "GHOST1", kitty: null,
            window: null });
        const joining = Sessions.joinedBy.held;
        const joinedAs = (address, session) => {
            Sessions.joinedBy.held = Object.assign({ [address]: "mycelium attach g" }, joining);
            const rides = Sessions.notReached(session);
            Sessions.joinedBy.held = joining;
            return rides;
        };
        const listed = () => [Sessions.notReached(find("OUTRCH")),
            Sessions.wanting.some(session => session.address === "OUTRCH"),
            Sessions.stopped.some(session => session.address === "OUTRCH"),
            Sessions.unreached, Sessions.riding, joinedAs("OUTSHW", find("OUTSHW")),
            [Sessions.notReached(ghost), joinedAs("GHOST1", ghost)]];
        Sessions.redialClock = () => markedAt + 59000;
        Sessions.redialTick();
        const rode = listed();
        Sessions.redialClock = () => markedAt + 61000;
        Sessions.redialTick();
        const left = listed();
        expect("a want rides out a minute of its machine's redial in what waits on him, no longer",
            JSON.stringify([rode, left]) === JSON.stringify([
                [60, true, false, "OUTSHW", true, 0, [0, 60]],
                [0, false, false, "OUTSHW", false, 0, [0, 0]]]),
            JSON.stringify([rode, left]));
        // Each is weighed at the clock itself, never at the instant the lists last turned:
        // by one a second after its mark it would seem to ride, a minute on, and rides none.
        Sessions.redialNow = markedAt + 1000;
        expect("one weighed after the lists last turned is weighed at the clock, not at the turn",
            Sessions.notReached(find("OUTRCH")) === 0 && !Sessions.riding
                && !Sessions.wanting.some(session => session.address === "OUTRCH"),
            JSON.stringify([Sessions.notReached(find("OUTRCH")), Sessions.riding]));
        // His node came back: it dates the mark from when the machine was last linked, here
        // 55 s before it saw the machine gone, and says that sight beside the mark. Weighed
        // 59 s after the sight the want waits on him still, and 61 s after it has left. The
        // sight is set on the session as the lists hold it, as the mark is below.
        const outPresence = find("OUTRCH").presence;
        outPresence.unreachableSeen = markedAt + 55000;
        Sessions.redialClock = () => markedAt + 55000 + 59000;
        Sessions.redialTick();
        const seenRode = listed();
        Sessions.redialClock = () => markedAt + 55000 + 61000;
        Sessions.redialTick();
        const seenLeft = listed();
        delete outPresence.unreachableSeen;
        expect("a want rides a minute from its node's sight of the machine gone, its mark older",
            JSON.stringify([seenRode, seenLeft]) === JSON.stringify([
                [60, true, false, "OUTSHW", true, 0, [0, 60]],
                [0, false, false, "OUTSHW", false, 0, [0, 0]]]),
            JSON.stringify([seenRode, seenLeft]));
        // His node was restarted with the link to its machine standing: the mark is dated from
        // that link's last keep, 75 s before the new run's sight, and all of it is put away as
        // seen gone. A second after that sight the want rides where the shell heard its
        // session in reach a second before the node stopped, and doesn't where it kept nothing.
        const reaching = Sessions.joinedBy.reached;
        Object.assign(outPresence, { unreachableSeen: markedAt + 75000,
            unreachableSeenFor: 75000 });
        Sessions.joinedBy.reached = Object.assign({ OUTRCH: markedAt + 74000 }, reaching);
        Sessions.redialClock = () => markedAt + 76000;
        Sessions.redialTick();
        const heardRode = listed();
        Sessions.joinedBy.reached = reaching;
        Sessions.redialClock = () => markedAt + 76001;
        Sessions.redialTick();
        const unheardLeft = listed();
        // Its records come again with the mark standing: what was kept of it is held, no
        // later than its node put time away to, and as the mark alone where the node put
        // none away, as one that was killed doesn't.
        const throughMark = (known, put) => {
            Object.assign(outPresence, { unreachableSeenFor: put });
            Sessions.joinedBy.reached = Object.assign({ OUTRCH: markedAt + known }, reaching);
            Sessions.relive();
            return Sessions.joinedBy.reached.OUTRCH - markedAt;
        };
        const held = [throughMark(74000, 75000), throughMark(90000, 75000),
            throughMark(40000, undefined)];
        Sessions.joinedBy.reached = reaching;
        expect("what was kept of one in reach is held through its mark, no later than its "
            + "node put time away to", JSON.stringify(held) === "[74000,75000,0]",
            JSON.stringify(held));
        delete outPresence.unreachableSeen;
        delete outPresence.unreachableSeenFor;
        expect("a want heard in reach until its node stopped rides from the new run's sight",
            JSON.stringify([heardRode, unheardLeft]) === JSON.stringify([
                [10, true, false, "OUTSHW", true, 0, [0, 0]],
                [0, false, false, "OUTSHW", false, 0, [0, 0]]]),
            JSON.stringify([heardRode, unheardLeft]));
        // One whose first rides nothing, only showing him something, asks a question beside
        // it and was marked later: thirty seconds after that mark the question rides, by
        // the words that joined its session, so the lists are weighed each ten seconds for
        // it alone, no first riding, and the journal is told; a minute after, neither. Its
        // row stood past its minute until some session moved, with no line to say it had
        // stood. Its mark is set on the session as the lists hold it: lists made again are
        // other sessions, and the cases below know theirs by which they are.
        const shwPresence = find("OUTSHW").presence;
        const besideAt = markedAt + 100000;
        shwPresence.unreachableSince = besideAt;
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [{ key: "want:agents:OUTSHW",
            kind: "want", address: "OUTSHW", wants: "approval", said: "Look: Read It",
            rings: false, putOff: false, known: "OUTSHW approval-1",
            also: [{ known: "OUTSHW question-2", wants: "question", said: "Which?",
                rings: false, putOff: false }] }] }));
        Sessions.joinedBy.held = Object.assign({ OUTSHW: "mycelium attach s" }, joining);
        const besideRides = () => [Sessions.riddenBeside, Sessions.riding,
            Sessions.notReached(find("OUTSHW")), Sessions.notReached(find("OUTRCH")),
            Sessions.standingThrough(find("OUTSHW")).filter(one => one.beside === true)
                .map(one => one.known)];
        Sessions.redialClock = () => besideAt + 30000;
        Sessions.redialTick();
        const besideRode = besideRides();
        Sessions.redialClock = () => besideAt + 61000;
        Sessions.redialTick();
        const besideLeft = besideRides();
        // Its node restarted with the link standing, as above: the question rides again
        // from the new run's sight where the shell knew its session in reach until the
        // node stopped, and not where it kept nothing.
        Object.assign(shwPresence, { unreachableSeen: besideAt + 75000,
            unreachableSeenFor: 75000 });
        Sessions.joinedBy.reached = Object.assign({ OUTSHW: besideAt + 74000 }, reaching);
        Sessions.redialClock = () => besideAt + 76000;
        Sessions.redialTick();
        const besideKnown = besideRides();
        Sessions.joinedBy.reached = reaching;
        Sessions.redialClock = () => besideAt + 76001;
        Sessions.redialTick();
        const besideUnknown = besideRides();
        delete shwPresence.unreachableSeen;
        delete shwPresence.unreachableSeenFor;
        expect("a thing asked beside a first rides from a new run's sight by what was known "
            + "of its session in reach",
            JSON.stringify([besideKnown, besideUnknown]) === JSON.stringify([
                ["OUTSHW", true, 0, 0, ["OUTSHW question-2"]], ["", false, 0, 0, []]]),
            JSON.stringify([besideKnown, besideUnknown]));
        Sessions.joinedBy.held = joining;
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [],
            gone: ["want:agents:OUTSHW"] }));
        shwPresence.unreachableSince = markedAt;
        expect("a thing asked beside a first that rides nothing keeps the lists riding while "
            + "it rides, no first riding, and no longer",
            JSON.stringify([besideRode, besideLeft]) === JSON.stringify([
                ["OUTSHW", true, 0, 0, ["OUTSHW question-2"]], ["", false, 0, 0, []]]),
            JSON.stringify([besideRode, besideLeft]));
        Sessions.redialClock = () => Date.now();
        Sessions.redialTick();
        // One of them only shows him something: his to read still, so For You is given it
        // to list as out of reach, and not the one that asks, which he couldn't answer.
        expect("a want out of reach that only shows Joel something is still his to read",
            Sessions.shownBeyondReach.map(session => session.address).join(" ") === "OUTSHW"
                && !Sessions.wanting.some(session => session.address === "OUTSHW"),
            JSON.stringify([Sessions.shownBeyondReach.map(session => session.address),
                Sessions.wanting.map(session => session.address)]));
        // One whose want only shows him something is his to read, so For You hears it
        // (`wanting`), and it needs him for nothing: no mark on its window, none in the margin.
        expect("a want that only shows Joel something is heard and needs him for nothing",
            Sessions.wanting.map(session => session.address).join(" ") === "OTHER2"
                && Sessions.needing.length === 0 && Sessions.waitingWindows === "",
            JSON.stringify([Sessions.wanting.map(session => session.address),
                Sessions.needing.map(session => session.address), Sessions.waitingWindows]));
        // One elsewhere with no way in is his to act on where the daemon serves its answers,
        // as it does OTHER2's, whatever the address's case, and not where it serves none.
        const noWayIn = address => ({ address: address, here: false, attach: null });
        expect("a want elsewhere whose answers are served is one Joel can act on",
            Sessions.reachable(noWayIn("other2")) && !Sessions.reachable(noWayIn("LIVE01")),
            JSON.stringify([Sessions.wants.OTHER2, Sessions.wants.LIVE01]));
        expect("Save It for Later can name the ask the daemon knows, whatever the address's case",
            Sessions.wantKnown("nowin6") === "NOWIN6 question@now"
                && Sessions.wantKnown("NOBODY") === "",
            Sessions.wantKnown("nowin6"));
        // The margin's pi says what the one needing him asks by this, never by its
        // presence's own line, which the daemon may hold back.
        expect("a want's line is said as the daemon serves it, none where it serves none",
            Sessions.wantLine("live01") === "Which tide?" && Sessions.wantLine("OTHER2") === ""
                && Sessions.wantLine("NOBODY") === "",
            JSON.stringify([Sessions.wantLine("live01"), Sessions.wantLine("OTHER2")]));
        expect("known as the daemon knows it, and rung for, being new",
            Sessions.key(live) === "LIVE01 question-1" && Sessions.ringing === live,
            `${Sessions.key(live)} ${Sessions.ringing?.address}`);
        // Its bell was held as it was first heard, the node marking Joel nowhere: his keys
        // read an hour still from this run's start (keysStill), and the bell asks that
        // too, since the mark says only that he told a session he was leaving (it rang at
        // 06:25Z on 2026-12-11 with his keys long still). With his keys in use the same
        // ask heard as new rings, though the shell still says him away by its own ten
        // minutes (the check's Away), which the bell no longer asks. Once the node
        // says his desktop marks him away, the same ask heard as new sounds nothing, its
        // session still the one rung for, and sounds again once the mark says he's here;
        // since when follows each mark as it stands, and is nothing while he's here;
        // the node is asked for a machine only as its mark moves. The first mark comes as
        // the watch's whole answer and each after as the change a node tells, only what
        // differs, so one marking him away again holds only if the record kept what the
        // change left out. What's said of each is read from the journal
        // (sessions-heard.sh).
        const bells = () => Niri.spawns.filter(one => one === "ring --volume=0.5 bell.oga").length;
        // Tells what stands as new by forgetting the names told, which makes new only an
        // ask that counts no raising: one that does is known by its raising having gone
        // by the bell (WantRaisings.js's wantWent), and stays silent through this.
        const heardAnew = () => {
            Sessions.told = {};
            Sessions.stoppedChanged();
            return bells();
        };
        // Each mark bears a time of its own, a minute after the last, so
        // since when is seen to be the standing mark's and no earlier one's.
        // They count on from an hour back and each is held to be behind
        // now: ahead of it they were times the Marked Away piece refuses,
        // and a count of this closure's calls, kept in a comment, went
        // false unseen (three councils, 2026-12-12).
        let stamp = Date.now() - 3600000;
        const marked = (word, told) => {
            stamp += 60000;
            expect("each mark's time in these cases is behind now", stamp < Date.now(),
                `${stamp} is not`);
            const mark = { mark: word, written: stamp };
            PiSource.markKind.said(JSON.stringify(told === "changed"
                ? { id: "all", changed: [{ key: "machine:here", here_mark: mark }] }
                : { id: "all", records: [{ key: "machine:here", name: Sessions.machine,
                    here: true, here_mark: mark }] }));
            const rings = heardAnew();
            const since = Sessions.markedSince === (word === "away" ? stamp : 0);
            return [Sessions.markedAway, rings, Sessions.ringing === live, since];
        };
        const firstHeard = bells();
        root.keysStill = false;
        const awayRung = heardAnew();
        Away.now = false;
        const bellsHeard = [firstHeard, awayRung, marked("away", "whole"),
            marked("here", "changed"), marked("away", "changed"), marked("here", "changed"),
            root.markWhen];
        expect("the want bell sounds but while his keys are an hour still or his mark says away",
            JSON.stringify(bellsHeard) === "[0,1,[true,1,true,true],[false,2,true,true],"
                + '[true,2,true,true],[false,3,true,true],["here_mark","first_look_over"]]',
            JSON.stringify(bellsHeard));
        // Marked here and his keys an hour still again, the shell's own ten minutes saying
        // him here: held as the mark holds it, and said apart in the journal, so each
        // silence is counted by itself. Then both saying him away, which the journal says
        // as the mark's, the word he gave himself; and both saying him here again, it
        // rings. The journal's counts of the two holds differ by that one hearing, so a
        // line said under the other's words is seen (sessions-heard.sh).
        root.keysStill = true;
        const stilled = [heardAnew(), Sessions.markedAway];
        const both = marked("away", "changed");
        root.keysStill = false;
        const awayHeard = [stilled, both, marked("here", "changed")];
        expect("the want bell is held while his keys are an hour still, whatever his mark says",
            JSON.stringify(awayHeard) === "[[3,false],[true,3,true,true],[false,4,true,true]]",
            JSON.stringify(awayHeard));
        // Marked here and his keys in use, a call a session holds until he's back rings as
        // any want does, by its flag or by the harness's words for a hold: he named his
        // silences, away, do not disturb and the lock, "otherwise, let the bell ring"
        // (2026-12-10), and away is asked of his mark and of his keys, never of what a
        // want says of itself. So the same call heard while his keys are an hour still is
        // held as any want is. Each want is put on the session's presence as it stands
        // here, where the ring reads it, and taken off after; it bears the stamp of the
        // daemon's record, as a presence in pace with it does, since one bearing another
        // is read as a pace behind and the record's own kind is said.
        const wanting = wants => {
            live.presence.wants = wants;
            return heardAnew();
        };
        const asked = Sessions.wants.LIVE01.since;
        const callHeld = { kind: "approval", since: asked, said: "Allow bash?", held: true };
        const callsHeard = [wanting(callHeld),
            wanting({ kind: "approval", since: asked, said: "Holds a call for you: bash" })];
        root.keysStill = true;
        callsHeard.push(wanting(callHeld));
        root.keysStill = false;
        live.presence.wants = undefined;
        expect("a call held until he's back rings the want bell but while he's away",
            JSON.stringify(callsHeard) === "[5,6,6]", JSON.stringify(callsHeard));
        // Marked here and his keys not still, his screen locked holds it: a silence he
        // named himself (2026-12-11: "my machine being locked would be another example").
        // The lock is let go at once after, as the cases that follow place what they open.
        Sessions.behindTheLock = true;
        const lockedHeard = heardAnew();
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        expect("the want bell is held while his screen is locked", lockedHeard === 6,
            `${lockedHeard} rung`);
        bellIsHeldOnACall(bells, heardAnew);
        bellAsksTheFocus(live, bells, heardAnew);
        bellAsksTheLayer(live, bells, heardAnew);
        bellAsksTheLock(live, bells, heardAnew);
        answerSoundsSofter(live, bells, marked);
        bellRingsForEachThing(live, bells);
        aBringBackRingsNothing(live, bells);
        aClearIsKeptAtHisSide(live, bells);
        aClearIsTakenBackByItsName();
        bellLeavesWhatCameUpFromBeneath(live, bells);
        bellLeavesWhatAStartSaysAgain(live, bells);
        bellLeavesTheBareApproval(bells);
        noticeLeavesWhatHeAnswered(live, bells);
        bellRingsOnceForAnAnswerTurnedBack(live, bells);
        bellRingsOnceForAnAnswerLetGo(live, bells);
        bellLeavesWhatAParkHeld(live, bells);
        bellAsksTheLayerOfAnAnswerBack(live, bells);
        aWantIsNoticedWhereItHadItsBell();
        bellLetsGoOfTheGone(bells);
        unheardAsksAreHis(bells);
        outOfReachAskStands(bells);
        anAnsweredAskStaysGone(bells);
        anAnswerThatReachedNobodyRingsNothing(bells);
        // Away again, as the check's Away began, for what waits for him to go, and his
        // keys still as they began, so nothing after rings.
        Away.now = true;
        root.keysStill = true;
        // One he puts off stays put off while its session stands on that
        // ask, though the daemon, whose hour for it is over or never began,
        // says nothing of it (this stand-in never does): among those put off,
        // which what waits on him leaves out, and rung for no more. An ask
        // of another name there is held by nothing, and each comes back as
        // it's let go.
        const clockWas = Sessions.wantsClock;
        const putAt = Date.now();
        Sessions.wantsClock = () => putAt;
        Sessions.putOffWant("live01", Sessions.wantKnown("LIVE01"));
        expect("an ask put off is kept with the kind the daemon says it is and when, its "
            + "session owed the telling",
            JSON.stringify(Sessions.wantsLeft.LIVE01) === JSON.stringify({
                known: "LIVE01 question-1", kind: "question", at: putAt,
                mark: "", whole: "", told: false }),
            JSON.stringify(Sessions.wantsLeft.LIVE01));
        const leftOff = [Sessions.putOff.LIVE01 === true,
            Sessions.stopped.some(session => session.address === "LIVE01")];
        // Asked of the daemon just now, so the shell asks it nothing more
        // of that ask until it has said it's put off (WantsLeft.js's again).
        expect("an ask just put off is held as asked of the daemon, so it's asked once",
            Sessions.wantsAgain["LIVE01 question-1"] === "LIVE01",
            JSON.stringify(Sessions.wantsAgain));
        Sessions.wantsLeave({ LIVE01: "LIVE01 question-0" });
        const otherAsk = [Sessions.putOff.LIVE01 === true,
            Sessions.stopped.some(session => session.address === "LIVE01")];
        Sessions.wantsLeave({});
        expect("an ask Joel put off stays out past the daemon's hour, and a new one never is",
            JSON.stringify([leftOff, otherAsk]) === "[[true,false],[false,true]]"
                && Sessions.ringing === live,
            JSON.stringify([leftOff, otherAsk, Sessions.ringing?.address ?? null]));
        // One of its kind that its session raised anew since, so named
        // otherwise, is the ask he put off, and his going to its session
        // changes nothing of that: only what it asks being new brings it
        // back (DM2UB0's terms, 2026-12-18), where a going there made the
        // one standing the one put off and let the next it raised need
        // him. One kept saying neither a mark nor a sum of what it asked
        // is held to its name alone, so the one standing needs him.
        const earlier = { known: "LIVE01 question-0", kind: "question", at: putAt };
        Sessions.wantsLeave({ LIVE01: Object.assign({ mark: "" }, earlier) });
        const raisedAnew = [Sessions.putOff.LIVE01 === true, Sessions.rang(live) === null];
        Sessions.visit("live01");
        const beenTo = [Sessions.putOff.LIVE01 === true, Sessions.wantsLeft.LIVE01.known];
        Sessions.wantsLeave({ LIVE01: earlier });
        const unweighed = [Sessions.wantsLeft.LIVE01?.known ?? null,
            Sessions.putOff.LIVE01 === true];
        Sessions.wantsLeave({});
        // Put off by the name of an ask its row showed, which the session
        // has since left for another: held to that name alone, the kind
        // standing now being none of its, so the one standing needs him.
        Sessions.putOffWant("live01", "LIVE01 question-0");
        const namedEarlier = [Sessions.wantsLeft.LIVE01, Sessions.putOff.LIVE01 === true];
        Sessions.wantsLeave({});
        putOffKnowsANewAsk(putAt);
        Sessions.wantsClock = clockWas;
        expect("an ask put off by a name its session no longer stands on keeps no kind, "
            + "and the one standing needs him",
            JSON.stringify(namedEarlier) === JSON.stringify([
                { known: "LIVE01 question-0", kind: "", at: putAt, mark: "",
                    whole: "", told: false }, false]),
            JSON.stringify(namedEarlier));
        expect("an ask put off stays out as its session raises it anew, and through his going "
            + "there, kept as it was; one kept with nothing it was weighed by is held to its "
            + "name alone",
            JSON.stringify([raisedAnew, beenTo, unweighed]) === JSON.stringify([
                [true, true], [true, "LIVE01 question-0"], ["LIVE01 question-0", false]]),
            JSON.stringify([raisedAnew, beenTo, unweighed]));
        putOffAgain();
        expect("its label shown, cut at its folder",
            live.title === "Live One" && live.folder === "core.nix", `${live.title} ${live.folder}`);
        expect("its quest's title and its folder as its record says them, not its label",
            other.title === "Lighthouse - Keep It Lit" && other.folder === "lamp",
            `${other.title} ${other.folder}`);
        // A record's folder is named at once however many slashes run
        // inside its path: walked from its end (Viewers.js's unslashed).
        const slashed = Sessions.named({ cwd: `/tmp${"/".repeat(2000000)}lamp//` });
        expect("a folder is named past a long run of slashes inside its path",
            slashed.folder === "lamp", slashed.folder);
        expect("of a kitty's several windows, the one opened with its app id",
            other.window.id === 21, other.window.id);
        expect("its kitty from its record's terminal",
            JSON.stringify(other.kitty) === '{"socket":"unix:@kitty-600","window":4}',
            JSON.stringify(other.kitty));
        expect("one the node says has ended, and one it passes over elsewhere, aren't there",
            Object.keys(Sessions.present).sort().join(" ")
                === "FARAWY LIVE01 NOWIN6 OTHER2 OUTRCH OUTSHW",
            Object.keys(Sessions.present).sort().join(" "));
        // LIVE01 here, and both elsewhere.
        expect("working, as each record says", Sessions.working === 3, Sessions.working);
        expect("a session is its window", Sessions.isOf(other) === "window:21", Sessions.isOf(other));
        // Asked to keep where a session's window is, as the move onto pi's
        // host asks before it closes it, the shell says whether it could,
        // beside the place the daemon kept from before it started, and
        // the daemon is told them all to keep.
        expect("a session's window kept", Sessions.keepPlace("s-OTHER2") === "kept"
            && JSON.stringify(Sessions.keptPlaces["s-OTHER2"] ?? null).startsWith(
                '{"workspace":3,"column":2,'), JSON.stringify(Sessions.keptPlaces));
        const keptNot = ["s-NOWIN6", "r-far", "s-nobody"].map(id => Sessions.keepPlace(id));
        expect("one with no window, or not here, keeps nothing", keptNot.every(answer =>
            answer === "no window to keep")
            && Object.keys(Sessions.keptPlaces).sort().join(" ") === "s-OTHER2 s-moving",
            keptNot.join(", "));
        Sessions.keepPlaces({});

        Sessions.goTo(other);
        expect("Go To focuses its window", JSON.stringify(Niri.acted) === '{"FocusWindow":{"id":21}}',
            JSON.stringify(Niri.acted));
        expect("and says Joel was at it, for what he took out of For You for it",
            root.visits[root.visits.length - 1] === String(other.address).toUpperCase(),
            root.visits.join(" "));
        const unseen = find("NOWIN6");
        expect("with no window niri shows, none", unseen.window === null,
            JSON.stringify(unseen.window));
        expect("a session with no window is itself", Sessions.isOf(unseen) === "agent:NOWIN6",
            Sessions.isOf(unseen));
        const unseenWent = Sessions.goTo(unseen);
        expect("Go To asks its kitty, saying it went", unseenWent === true
            && Niri.spawned.join(" ")
            === "kitten @ --to unix:@kitty-700 focus-window --match id:2", Niri.spawned.join(" "));
        elsewhere();
        parks();
        lastBoot();
        stage = "reopening";
    }

    // Those on the realm's other machines, as the node tells of them.
    function elsewhere() {
        const far = find("FARAWY");
        const out = find("OUTRCH");
        expect("one elsewhere says its machine", !far.here && far.machine === "lighthouse"
            && far.reachable, JSON.stringify(far));
        expect("one out of reach says so", !out.reachable && out.attach === null,
            JSON.stringify(out));
        expect("this machine's first", Sessions.running.slice(0, 3).every(session => session.here),
            Sessions.running.map(session => session.address).join(" "));
        const farWent = Sessions.goTo(far);
        const joined = Niri.spawned.join(" ");
        expect("and says it went", farWent === true, String(farWent));
        expect("Go To joins it by its node's words, under the script that says how they end",
            inSessions(joined) === `sessions ${ends}FARAWY zsh -lic mycelium attach r-far`
            && Sessions.joinEnds.endsWith("/join-ends.sh")
            && !Sessions.joinEnds.startsWith("file:"), joined);
        // A join's words ended by themselves, as the script says (its own
        // case's, a-join-cut-tells-the-shell): only one that ended badly
        // under a session another machine runs is said to the daemon, by
        // its address alone, OUTRCH's too, whose machine is out of reach,
        // as a room's is when the way to it drops. One that ended well,
        // one this machine runs, with a window (LIVE01) or none (NOWIN6),
        // one nobody runs and words of no such shape are said nothing of
        // (forgetting reads what was asked).
        expect("one here in no window niri lists is here all the same",
            find("NOWIN6").here === true && !find("NOWIN6").window,
            JSON.stringify(find("NOWIN6")));
        for (const [address, code] of [["FARAWY", "0"], ["LIVE01", "255"], ["NOWIN6", "255"],
            ["NOBODY", "255"], ["FARAWY", "x"], ["FARAWY", "0255"], ["FARAWY x", "255"],
            ["OUTRCH", "255"], ["FARAWY", "255"]])
            Sessions.joinEnded(address, code, "pi-session.9");
        // Its window opens on its orchestrator's workspace, never on the
        // one Joel is on, keeping niri's token, since he asked for it (Joel,
        // 2026-11-15 18:45: one "materialize[d] on my main chrome workspace").
        // The token alone never took him there; the shell focuses the window
        // once niri lists it
        // (modules/quickshell/tests/sessions-go-to-focuses.qml).
        const opened = Niri.acted?.OpenNextWindowOn;
        expect("one elsewhere opens on its orchestrator's workspace",
            opened?.reference?.Id === 8 && opened?.app_id === asked(joined)?.classed,
            JSON.stringify(Niri.acted));
        expect("and keeps niri's token", !joined.includes("XDG_ACTIVATION_TOKEN"), joined);
        portals(far, out);
        portalsShown(far, out, find("LIVE01"));
        const outWent = Sessions.goTo(out);
        expect("one out of reach isn't joined", root.unjoined === "OUTRCH", root.unjoined);
        // Said false, so a Go To from a link with the launcher shut opens it to say why, rather
        // than telling a launcher nobody opens (KP0L6A, 2026-11-24 [00902e94]).
        expect("and says it didn't go", outWent === false, String(outWent));
        // Parked on another machine, woken there, its window opens there, which takes Joel
        // nowhere, so a Go To that can't reach it still says it didn't go, rather than the wake
        // hiding it (#6519's review).
        const outParked = Object.assign({}, out, { presence: Object.assign({}, out.presence,
            { state: "parked" }) });
        root.unjoined = "";
        const outWoke = Sessions.wakeToGo(outParked, out);
        expect("one parked elsewhere and out of reach, woken, still says it didn't go",
            outWoke === false && root.unjoined === "OUTRCH",
            JSON.stringify([outWoke, root.unjoined]));
        decides(outParked, out);
        hosts();
        Sessions.steer("farawy", { act: "pause" }, (put, answer, sent) => {
            root.farawyTold = [put, answer?.error?.message ?? null, sent];
        });
        expect("an act of his steered to a session says he was at it, refused or not",
            root.visits[root.visits.length - 1] === "FARAWY", root.visits.join(" "));
        // The long s reads as S in capitals: steered by, it would go to
        // the session at the S, and say he was at that one.
        let odd = null;
        Sessions.steer("\u017farawy", { act: "pause" }, (put, answer, sent) => {
            odd = [put, answer, sent];
        });
        expect("a steer by a name out of an address's shape is told unsent at once, he at none",
            JSON.stringify(odd) === "[false,null,false]"
                && root.visits[root.visits.length - 1] === "FARAWY",
            JSON.stringify([odd, root.visits.slice(-2)]));
        // And pi's source, asked by one itself, asks the node nothing.
        let direct = "unsaid";
        PiSource.steer("\u017farawy", { act: "pause" }, answer => {
            direct = answer;
        });
        expect("pi's source sends no steer by such a name, telling its caller at once",
            direct === null, JSON.stringify(direct));
        // Nor is what became of a steer said of any session by such a name,
        // or he said to have been at one.
        const blamed = root.unsteeredAt.length;
        const put = Sessions.steered("\u017farawy", { error: { message: "refused" } }, "pause");
        Sessions.visit("\u017farawy");
        expect("a refusal by a name out of the shape is no session's, and no visit",
            put === false && root.unsteeredAt.length === blamed
                && root.visits[root.visits.length - 1] === "FARAWY",
            JSON.stringify([put, root.unsteeredAt.slice(blamed), root.visits.slice(-2)]));
        // Nor is one parked at such a name woken; that the node was asked
        // none of the three is read as the last stage ends (lost).
        Sessions.wake({ address: "\u017foddly", presence: { session: "s-oddly",
            addresses: ["\u017foddly"], state: "parked" } });
    }
    // What the refused steer's caller was told: not put, the node's
    // refusal, and sent, so a caller tells it from one never sent.
    property var farawyTold: null

    // A Go To on a session elsewhere with no ostiole open to show it
    // (Sessions' portalOn): the portal on it, by the Portal entry's words
    // and its address, under a session's app id written from the address,
    // where its join opened before; once, while it's coming; its window
    // raised rather than a second once niri lists it; and with no Portal
    // installed a bare join, or with no words to join by a refusal. The
    // ostioles are asked after here as an address listing none answers, at
    // once (go-to-ends-in-the-ostiole-used-last asks the address itself).
    function portals(far, out) {
        const shows = Sessions.ostioleShows;
        Sessions.ostioleShows = (session, press) =>
            press.ended(Sessions.openedOwn(session, "") ? "own" : "refused");
        // The node's sessions are heard once the source sorts them, never as
        // the lists are only made again, which a window's coming does too
        // and says nothing of the node (Sessions' heard).
        Sessions.heard = false;
        Sessions.relive();
        const remade = Sessions.heard;
        PiSource.sorted();
        expect("the node's sessions are heard as the source sorts them, not as lists are remade",
            remade === false && Sessions.heard === true, `${remade} ${Sessions.heard}`);
        // The join made a moment ago is let go, so each press here is judged
        // by itself, never passed as still coming.
        Sessions.attaching = ({});
        let before = Niri.spawns.length;
        Sessions.portalWords = [];
        const joins = Sessions.wakeToGo(null, far);
        const bare = Niri.spawned.join(" ");
        expect("with no Portal installed Go To joins it bare",
            joins === true && Niri.spawns.length === before + 1
            && inSessions(bare) === `sessions ${ends}FARAWY zsh -lic mycelium attach r-far`
            && /^pi-session\.[1-9]\d*$/.test(asked(bare)?.classed ?? ""), bare);
        Sessions.attaching = ({});
        before = Niri.spawns.length;
        Sessions.portalWords = ["/bin/portal", "--hold"];
        Niri.acted = null;
        const opened = Sessions.wakeToGo(null, far);
        const ported = Niri.spawned.join(" ");
        expect("Go To opens the portal on one elsewhere, its address behind a --",
            opened === true && Niri.spawns.length === before + 1
            && inSessions(ported) === "sessions /bin/portal --hold -- FARAWY", ported);
        // f, a, r, a, w and y by their codes, five digits each, behind the 0 no
        // counted number opens with.
        const named = "pi-session.0001020009700114000970011900121";
        const placed = Niri.acted?.OpenNextWindowOn;
        expect("under a session's app id written from the address, on its orchestrator's "
            + "workspace", asked(ported)?.classed === named && placed?.app_id === named
            && placed?.reference?.Id === 8,
            JSON.stringify([asked(ported), Niri.acted]));
        const again = Sessions.wakeToGo(null, far);
        expect("a second press while it's coming opens no second",
            again === true && Niri.spawns.length === before + 1,
            Niri.spawns.slice(before).join("\n"));
        // Still coming long past a join's five seconds, as a viewer is waited for.
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [named]: Date.now() - Sessions.viewPatience + 5000 });
        const slow = Sessions.wakeToGo(null, far);
        expect("nor a press while it has been coming for most of a viewer's wait",
            slow === true && Niri.spawns.length === before + 1,
            Niri.spawns.slice(before).join("\n"));
        // Its window listed: coming no longer, raised, and no second opened.
        const listed = Niri.windows;
        const window = { id: 77, pid: Number(Sessions.sessionsKittyPid || 600), title: "Far",
            opened: named };
        Niri.windows = Object.assign({}, listed, { "77": window });
        Sessions.windowHeard(window);
        expect("its window listed, it's coming no longer",
            Sessions.attaching[named] === undefined, JSON.stringify(Sessions.attaching));
        // Listing it focused it once, as any Go To's window is (focusOpened):
        // forgotten, so what the press itself asks of niri is what's read.
        Niri.acted = null;
        const raised = Sessions.wakeToGo(null, far);
        expect("a press with its portal's window listed raises that window",
            raised === true && Niri.acted?.FocusWindow?.id === 77
            && Niri.spawns.length === before + 1,
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(before).join("\n")}`);
        // Closed, the next press opens it again at once.
        Niri.windows = listed;
        const reopened = Sessions.wakeToGo(null, far);
        expect("a press after its window closed opens the portal again",
            reopened === true && Niri.spawns.length === before + 2
            && asked(Niri.spawned.join(" "))?.classed === named,
            Niri.spawns.slice(before).join("\n"));
        // No kitty took it, as the script says with when it began: an ask
        // made since is left coming, as is one whose time doesn't read, one
        // whose kitty only didn't answer, its window maybe on its way, and
        // that give-up's repeat without its cause; one made no later than
        // the script began is let go, so the next press opens it afresh
        // rather than going nowhere for the wait.
        const askedAt = Sessions.attaching[named];
        const kept = [];
        for (const [began, cause] of [[String(askedAt - 1), "none"], ["soon", "none"],
            [String(askedAt), "unanswered"], [String(askedAt), ""],
            [String(askedAt), "none"]]) {
            Sessions.untaken(named, began, cause);
            kept.push(Sessions.attaching[named] === askedAt);
        }
        const afresh = Sessions.wakeToGo(null, far);
        expect("only a name a portal is given is a portal's", Sessions.aPortalsName(named)
            && !Sessions.aPortalsName(`${named}1`) && !Sessions.aPortalsName("pi-session.0")
            && !Sessions.aPortalsName("pi-session.12"), named);
        expect("a portal no kitty took is coming no longer, and the next press asks afresh",
            kept.join() === "true,true,true,true,false" && afresh === true
            && Niri.spawns.length === before + 3
            && asked(Niri.spawned.join(" "))?.classed === named,
            `${kept} ${JSON.stringify(Sessions.attaching)} ${Niri.spawns.length - before}`);
        root.unjoined = "";
        // Refused as it's pressed, no ostiole asked first, so the press
        // is told it didn't go while what pressed still listens.
        Sessions.ostioleShows = () => {
            root.unjoined += " asked";
        };
        const refused = Sessions.wakeToGo(null, out);
        expect("one with no words to join by is refused unjoined, as a bare join refuses it",
            refused === false && root.unjoined === "OUTRCH"
            && Niri.spawns.length === before + 3, `${refused} ${root.unjoined}`);
        root.unjoined = "";
        Sessions.ostioleShows = shows;
        Sessions.portalWords = null;
        Sessions.attaching = ({});
    }

    // The want bell asks what the window with the keys shows as a want is
    // first heard: one he's looking at rings nothing, in its session's own
    // window or in a portal showing its cell, and rings where the portal
    // shows another cell, where its line isn't a running portal's, and in
    // a terminal with no portal. Each row is the bells one hearing adds:
    // `bells` counts those so far and `heardAnew` tells the ask as new.
    // An ask that offers him answers is kept with a mark of what it said
    // and offered, so one of its kind its session raises after that says
    // or offers other things is a new ask (WantsLeft.js's another): it
    // rings and is among those that wait on him, where one put off hid
    // every ask of its kind until he went to its session, and a look
    // with three answers raised four minutes after he put one off rang
    // for nothing and was listed nowhere (Joel's desktop, 2026-12-11).
    // OUTRCH's is such an ask, out of reach, so nothing here rings for it
    // and what is asked is whether it's among those that ring and those
    // put off; the bell not rung for one put off is said in the journal
    // once (sessions-heard.sh).
    function putOffKnowsANewAsk(putAt) {
        Sessions.putOffWant("outrch", Sessions.wantKnown("OUTRCH"));
        const kept = Sessions.wantsLeft.OUTRCH;
        expect("an ask put off that offers answers is kept with a mark of them, one of "
            + "them with what it asks in whole, and the daemon's sum of it, none of its words",
            /^[0-9a-f]{16}$/u.test(kept?.mark ?? "") && kept?.kind === "approval"
                && /^[0-9a-f]{16}$/u.test(kept?.whole ?? "") && kept?.whole !== kept?.mark
                && kept?.sum === "0f1e2d3c4b5a6978" && !JSON.stringify(kept).includes("tide"),
            JSON.stringify(kept));
        // One whose whole the daemon held back says none to weigh, so it
        // is kept with no whole and nothing but its name is shown to be
        // it: kept with the mark of its line and answers as its whole,
        // another command under the same line had the daemon asked to
        // put it off too (a council, 2026-12-12). Told so and put off
        // again, over the one above, then told as it was.
        const served = Sessions.wantRecords.OUTRCH;
        const retold = one => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [one] }));
        retold(Object.assign({}, served, { whole: "", withheld: true }));
        Sessions.putOffWant("outrch", served.known);
        const heldBack = Sessions.wantsLeft.OUTRCH;
        retold(served);
        expect("an ask put off whose whole the daemon held back is kept with its mark and "
            + "no whole",
            heldBack?.mark === kept?.mark && heldBack?.known === kept?.known
                && !("whole" in (heldBack ?? { whole: "" })),
            JSON.stringify(heldBack));
        // One kept with no sum under the name it stands under, as
        // before the daemon served sums, takes the sum its record
        // says once it says one (WantsLeft.js's summedBy). Driven
        // here through the records as they move, the one road by
        // which it is taken: held by the cases of that file alone,
        // nothing showed the shell kept what was taken (a council,
        // 2026-12-12).
        Sessions.wantsLeave({ OUTRCH: { known: kept?.known, kind: "approval",
            at: putAt, mark: kept?.mark, whole: kept?.whole } });
        retold(Object.assign({}, served, { sum: "" }));
        const unsummed = Sessions.wantsLeft.OUTRCH?.sum;
        retold(served);
        expect("an ask kept with no sum takes none while the daemon serves the ask under "
            + "its name none, and the daemon's sum of it once it serves one, kept as taken",
            unsummed === undefined && Sessions.wantsLeft.OUTRCH?.sum === kept?.sum,
            JSON.stringify([unsummed, Sessions.wantsLeft.OUTRCH]));
        // What he put off was an earlier ask of the kind, marked as given:
        // the one standing is that ask raised anew, another, or unknown.
        const earlier = mark => ({ OUTRCH: Object.assign({ known: "OUTRCH approval-0",
            kind: "approval", at: putAt }, mark === null ? {} : { mark: mark }) });
        const stands = () => [Sessions.putOff.OUTRCH === true, "OUTRCH" in Sessions.rings,
            Object.keys(Sessions.hushed), Object.keys(Sessions.wantsAgain)];
        const heard = [kept?.mark ?? "", "0123456789abcdef", "", null].map(mark => {
            Sessions.wantsLeave(earlier(mark));
            return stands();
        });
        // Kept with what it asked in whole and the daemon's sum, as
        // the shell keeps one now, the one standing is shown to be that
        // ask raised anew, so the daemon is asked to put it off by the
        // name it stands under. With another whole kept, or another
        // sum, it is a new ask. Kept with its whole and no sum, as a
        // shell from before the daemon's sums kept one, it is held to
        // be that ask as the first above is and asked for no more than
        // it: it comes after a new ask, which lets go of the names
        // asked for, so asked for here it would be asked a third time
        // by its own name, which forgetting reads. Before that one it
        // could not be told from one shown (a council, 2026-12-12).
        // Each row says the names asked for as it stands, so held is
        // told from shown in place, wherever its row sits (a later
        // council, the same day).
        const summed = kept?.sum ?? "";
        for (const [whole, sum] of [[kept?.whole ?? "", summed], ["0123456789abcdef", null],
            [kept?.whole ?? "", null], [kept?.whole ?? "", "0123456789abcdef"]]) {
            Sessions.wantsLeave({ OUTRCH: Object.assign({}, earlier(kept?.mark ?? "").OUTRCH,
                { whole: whole }, sum === null ? {} : { sum: sum }) });
            heard.push(stands());
            if (sum === summed)
                putOffStandsForFew(served);
        }
        // One that stood before this shell began rang for nothing as it
        // began, so its being put off is said by no line. Put off as an
        // earlier ask of its kind that offers no answers, so it is only
        // held to be that one and the daemon is asked nothing of it
        // (forgetting reads what was asked). And it spends none of
        // the few lines said for the ask he put off, no line being
        // said for it: counted first, it left one fewer for the names
        // that say theirs (a council, 2026-12-12).
        Sessions.wantsLeave({ STOOD9: { known: "STOOD9 question-earlier", kind: "question",
            mark: "", at: putAt } });
        heard.push([Sessions.putOff.STOOD9 === true, "STOOD9" in Sessions.rings,
            Object.keys(Sessions.hushed), "\nSTOOD9 question-earlier" in Sessions.unrung]);
        Sessions.wantsLeave({});
        expect("an ask raised anew as it was stays put off and rings for nothing; one that says "
            + "or offers other things, or follows one that offered none or one kept before "
            + "marks were, which says nothing it was weighed by, rings and is put off no "
            + "more, each asked for by no name; after one kept with what it asked in whole "
            + "and the daemon's sum of it, it stays put off and is asked for by its name; "
            + "it is put off no more after one that asked another thing in whole; after "
            + "one kept with its whole and no sum it stays put off, asked for by no name; "
            + "it is put off no more "
            + "after one the daemon summed otherwise; and one that stood before the shell "
            + "began is put off as any is, and counts no line said",
            JSON.stringify(heard) === JSON.stringify([
                [true, false, ["OUTRCH approval-1"], []], [false, true, [], []],
                [false, true, [], []], [false, true, [], []],
                [true, false, ["OUTRCH approval-1"], ["OUTRCH approval-1"]],
                [false, true, [], []], [true, false, ["OUTRCH approval-1"], []],
                [false, true, [], []], [true, false, ["STOOD9 question-0"], false]]),
            JSON.stringify(heard));
    }

    // A session that names its ask anew at each making had the daemon
    // asked at each, with no end: no more than a few names are asked for
    // as standing for one ask he put off (WantsLeft.js's dueFor), and
    // the shell keeps them between its passes, each of which sees one
    // name alone. `served` is the ask standing, already asked for as
    // standing for an earlier one of the same whole; told under nine
    // more names, the first seven are asked for, which makes eight, and
    // the last two only held to be it, still out of the bell and For
    // You. Told under its own name again, it is asked for once more,
    // as any name its session left and came back to is (forgetting
    // reads what the daemon was asked). Each hushed is kept with the
    // name of the ask he put off it is held to be, which the put-off
    // line counts its names under: worked out where the line is said,
    // it could be weighed against the record before (a council,
    // 2026-12-12).
    function putOffStandsForFew(served) {
        const names = [11, 12, 13, 14, 15, 16, 17, 18, 19].map(at => `OUTRCH approval-${at}`);
        for (const known of names) {
            Sessions.wantsKind.said(JSON.stringify({ id: "all",
                changed: [Object.assign({}, served, { known: known })] }));
        }
        const stood = [Sessions.wantsStood["OUTRCH\nOUTRCH approval-0"] ?? [],
            Sessions.putOff.OUTRCH === true, "OUTRCH" in Sessions.rings,
            Sessions.hushed[names[8]]?.held, Sessions.unrung["\nOUTRCH approval-0"]];
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [served] }));
        expect("an ask named anew at each making is asked for under eight names and no "
            + "more, and stays put off under the ninth, held to be the one he put off, "
            + "whose line is counted for eight names",
            JSON.stringify(stood) === JSON.stringify([
                [served.known].concat(names.slice(0, 7)), true, false, "OUTRCH approval-0",
                8]),
            JSON.stringify(stood));
    }

    // The bell rings for each thing a session asks him, never once for the
    // session: a look laid while its question stood made no sound, had no
    // notice and left no line (his desktop, 2026-12-12). The daemon serves
    // what stands beside the want a session leads with (`also`), told here
    // as the daemon tells a record anew. The look rings once, its line
    // naming it (sessions-heard.sh), and is what the notice says while it
    // stands; what only waits beside it rings for nothing. Put off as his
    // key puts it off, the look rings no more and the notice goes, the
    // question still his to go to, and the daemon telling a record anew
    // leaves it so; with the question put off in its place, the look
    // rings on and the notice says it still. Told gone and told again, it
    // rings no second time, and one stamped before this shell began adds
    // no bell and is no notice: a shell begun again rang once for each
    // thing already standing were that not held for each. And where
    // he can't act on the session from here, it is rung for only by the
    // thing whose answers the daemon serves. Each is put off by itself:
    // the look by his key, then the question, and both stay put off,
    // each kept with its kind; held one to a session, the question's
    // put-off let the look go and its notice came back.
    function bellRingsForEachThing(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const now = new Date().toISOString();
        const look = { known: "LIVE01 approval-2", wants: "approval", since: now, rings: true,
            putOff: false, said: "Look: The tide table at three depths",
            answers: { offers: [{ label: "Yes" }], own: false, choices: [
                { value: "keep", label: "Keep It", description: "", recommended: false }] } };
        const stuck = { known: "LIVE01 blocked-3", wants: "blocked", since: now, rings: false,
            putOff: false, said: "no road on" };
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const stands = () => [bells(), Sessions.key(live), Sessions.ringing === live,
            String(Sessions.rang(live)?.said ?? ""),
            Sessions.stopped.filter(session => session.address === "LIVE01").length];
        const before = bells();
        told([look, stuck]);
        const laid = stands();
        const far = Sessions.things({ address: "live01", here: false, attach: null })
            .map(one => one.known);
        // All it asks that he hasn't put off, what rings for nothing with it: what For
        // You gives a place (standingHere), where the bell reads what rings alone.
        const allLaid = Sessions.standingHere(live).map(one => one.known);
        Sessions.putOffWant("live01", look.known);
        // The daemon's hour for it over, the look he put off is asked of
        // the daemon again as any ask he put off is, though it stands
        // beside its session's first (the forgetting stage reads what
        // the daemon was asked).
        told([Object.assign({}, look, { putOff: true, rings: false })]);
        told([look]);
        const putOff = stands();
        const allOff = Sessions.standingHere(live).map(one => one.known);
        Sessions.wantsLeave({});
        Sessions.putOffWant("live01", Sessions.wantKnown("LIVE01"));
        told([look, stuck]);
        const firstOff = stands();
        Sessions.wantsLeave({});
        told([]);
        told([look, stuck]);
        const again = stands();
        const old = { known: "LIVE01 approval-0", wants: "approval", rings: true,
            since: "2000-01-01T00:00:00.000Z", putOff: false, said: "Look: The old chart" };
        told([stuck, old]);
        const oldLaid = stands();
        told([look, stuck]);
        Sessions.putOffWant("live01", look.known);
        Sessions.putOffWant("live01", first.known);
        const bothOff = [Sessions.rings.LIVE01 === undefined,
            Sessions.everyAsked("live01").map(one => [one.known, one.putOff]),
            [].concat(Sessions.wantsLeft.LIVE01).map(one => [one.known, one.kind])];
        // A newer ask of the question's kind beside it, silent here so no
        // bell is counted: the question he put off stands under its own
        // name, so the newer is none he put off.
        const newer = { known: "LIVE01 question-9", wants: "question", since: now,
            rings: false, putOff: false, said: "And which depth?" };
        told([look, stuck, newer]);
        const besideOff = [Sessions.putOff.LIVE01 === true, Sessions.everyAsked("live01")
            .filter(one => one.known === newer.known).map(one => one.putOff)];
        // One the daemon says is put off that no record of his here holds, as in a shell
        // begun again without it, is not told. Nor, where he can't act on the session
        // from here, is any but the thing whose answers the daemon serves, though all
        // of it still stands (asksStanding), which keeps a look to read his meanwhile.
        Sessions.wantsLeave({});
        told([Object.assign({}, look, { putOff: true, rings: false }), stuck]);
        const daemonOff = Sessions.standingHere(live).map(one => one.known);
        told([look, stuck]);
        const farAll = [Sessions.standingHere({ address: "live01", here: false, attach: null })
            .map(one => one.known), Sessions.asksStanding.LIVE01.map(one => one.known)];
        // Its machine's link being made again, each thing he could act on before the mark
        // keeps its place for a minute (standingThrough): by the answers the daemon serves
        // of it, or, the words that joined its session kept, whatever it is; none a minute
        // on. Of what he can act on from here (standingHere) it has none throughout.
        const lostAt = Date.now();
        const lost = { address: "live01", here: false, attach: null, reachable: false,
            presence: { unreachableSince: lostAt } };
        const through = () => [Sessions.standingThrough(lost).map(one => one.known),
            Sessions.standingHere(lost).length, Sessions.besideNotReached(lost, stuck),
            Sessions.besideNotReached(lost, look)];
        const joinedWas = Sessions.joinedBy.held;
        Sessions.redialClock = () => lostAt + 20000;
        Sessions.redialTick();
        const servedRode = through();
        Sessions.joinedBy.held = Object.assign({ live01: "mycelium attach l" }, joinedWas);
        const joinedRode = through();
        Sessions.redialClock = () => lostAt + 61000;
        Sessions.redialTick();
        const rodeOver = through();
        Sessions.joinedBy.held = joinedWas;
        Sessions.redialClock = () => Date.now();
        Sessions.redialTick();
        Sessions.wantsLeave({});
        told(null);
        Sessions.rung = rungWas;
        expect("each thing a session asks is put off by itself, and all it asks is said "
            + "with what he put off",
            JSON.stringify(bothOff) === JSON.stringify([true,
                [["LIVE01 question-1", true], [look.known, true], [stuck.known, false]],
                [[look.known, "approval"], ["LIVE01 question-1", "question"]]]),
            JSON.stringify(bothOff));
        expect("all a session asks that he hasn't put off is told, what rings for nothing "
            + "with it, and one he put off is not",
            JSON.stringify([allLaid, allOff]) === JSON.stringify([
                ["LIVE01 question-1", look.known, stuck.known], ["LIVE01 question-1"]]),
            JSON.stringify([allLaid, allOff]));
        expect("one the daemon alone says is put off is not told, and where he can't act on "
            + "its session from here only the thing with answers served is, all still standing",
            JSON.stringify([daemonOff, farAll]) === JSON.stringify([
                ["LIVE01 question-1", stuck.known],
                [[look.known], ["LIVE01 question-1", look.known, stuck.known]]]),
            JSON.stringify([daemonOff, farAll]));
        expect("what a session asks rides a minute of its machine's redial by what he could "
            + "act on it by before, and none past it",
            JSON.stringify([servedRode, joinedRode, rodeOver]) === JSON.stringify([
                [[look.known], 0, 0, 20],
                [["LIVE01 question-1", look.known, stuck.known], 0, 20, 20],
                [[], 0, 0, 0]]),
            JSON.stringify([servedRode, joinedRode, rodeOver]));
        expect("a newer ask of a kind he put off is none he put off while the one put off "
            + "stands beside it under its own name, and its session stays put off by its first",
            JSON.stringify(besideOff) === "[true,[false]]", JSON.stringify(besideOff));
        expect("the bell rings once for each thing a session asks, and its notice says the one "
            + "rung for",
            JSON.stringify([laid, far, putOff, firstOff, again, oldLaid])
                === JSON.stringify([
                    [before + 1, look.known, true, look.said, 1], [look.known],
                    [before + 1, "LIVE01 question-1", false, "Which tide?", 1],
                    [before + 1, look.known, true, look.said, 1],
                    [before + 1, look.known, true, look.said, 1],
                    [before + 1, "LIVE01 question-1", false, "Which tide?", 1]]),
            JSON.stringify([before, laid, far, putOff, firstOff, again, oldLaid]));
    }

    // An ask he brings back from Later is one he has had, so its row's
    // return rings nothing and puts no notice up, however it stood before
    // (DM2UB0's terms, 2026-12-18: silent at his own act). Brought back,
    // the daemon serves it ringing as any ask (wants.rs). One the daemon
    // alone held saved, raised since the shell began, never went by the
    // bell here, and read as new it rang; and one the bell last rang for,
    // saved while its notice stood, came back with that notice up again.
    function aBringBackRingsNothing(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const now = new Date().toISOString();
        const look = (known, said) => ({ known: known, wants: "approval", since: now,
            rings: true, putOff: false, said: said, answers: { offers: [{ label: "Yes" }],
                own: false, choices: [{ value: "keep", label: "Keep It", description: "",
                    recommended: false }] } });
        const saved = one => Object.assign({}, one, { rings: false, putOff: true, later: true });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const before = bells();
        const noticed = () => Sessions.ringing === null ? "" : Sessions.rung;
        const stood = noticed();
        const stands = one => [bells() - before, Sessions.wantSaved("live01", one.known),
            noticed()];
        const unheard = look("LIVE01 approval-7", "Look: The harbour chart");
        told([saved(unheard)]);
        const kept = stands(unheard);
        Sessions.wantBroughtBack("live01", unheard.known);
        told([unheard]);
        const back = stands(unheard);
        const rang = look("LIVE01 approval-8", "Look: The tide gauge");
        told([rang]);
        const up = stands(rang);
        // Saved by the daemon's word first, so the shell asks it of the
        // daemon no second time as its own record comes.
        told([saved(rang)]);
        Sessions.wantsLeave({ LIVE01: { known: rang.known, kind: "approval",
            at: Date.now(), told: true } });
        const off = stands(rang);
        Sessions.wantBroughtBack("live01", rang.known);
        told([rang]);
        const returned = stands(rang);
        Sessions.wantsLeave({});
        told(null);
        Sessions.rung = rungWas;
        expect("an ask the daemon alone held saved, brought back, rings nothing and has no "
            + "notice, though it never went by the bell",
            JSON.stringify([kept, back]) === JSON.stringify([[0, true, stood],
                [0, false, stood]]),
            JSON.stringify([kept, back]));
        expect("and one that rang, saved with its notice up, brings neither back with it",
            JSON.stringify([up, off, returned]) === JSON.stringify([[1, false, rang.known],
                [1, true, ""], [1, false, ""]]),
            JSON.stringify([up, off, returned]));
    }

    // An ask he clears with dd is kept at his side, in the record of asks
    // put off, marked cleared and owed its telling: it is out of what
    // needs him and of Later, and listed among those cleared, while its
    // session asks the same by the daemon's sum of it, under whatever
    // name; one that asks something new needs him again, said back as
    // one he cleared. The daemon is asked for its hour alone, never to
    // save it (the forgetting stage reads what it was asked). His u
    // puts the record back as it was and asks the daemon's hold back.
    // Its session awake and in reach is told as the machine's own line,
    // once however often it is looked for, by no going there of his,
    // and one listed no more is asked nothing and owed still
    // (sessions-heard.sh counts what the journal is told of each). And
    // the asks Agents' row held as he took it out are carried into
    // Later as saved, none cleared and no session owed a telling, the
    // names of no ask given back for that row to keep.
    function aClearIsKeptAtHisSide(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const at = Date.now();
        const stuck = (known, sum, since, rings) => ({ known: known, wants: "blocked",
            since: new Date(since).toISOString(), rings: rings === true, putOff: false,
            said: "no road on", sum: sum });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const before = bells();
        const stands = known => [Sessions.standingHere(live).some(one => one.known === known),
            Sessions.clearedAsks.map(each => each.one.known),
            Sessions.wantSaved("live01", known), bells() - before];
        const one = stuck("LIVE01 blocked-5", "a1a1a1a1a1a1a1a1", at - 2000);
        told([one]);
        const stood = stands(one.known);
        Sessions.clearWant("live01", one.known);
        const kept = Sessions.wantsLeft.LIVE01;
        const cleared = stands(one.known);
        const owed = [Sessions.clearsOwedAwake, Sessions.clearTellsNow("live01"),
            Sessions.clearTellsNow("nobody")];
        // Its machine out of reach, and past the minute its want rides
        // one out: it is told nothing until it is back, and the foot
        // promises no telling as the launcher closes.
        live.reachable = false;
        const steersWere = root.steers.length;
        Sessions.clearsTell("He cleared it.");
        const away = [Sessions.notReached(live), Sessions.clearTellsNow("live01"),
            root.steers.length - steersWere];
        live.reachable = true;
        // The daemon's hour for it over, it is asked for again by its
        // own name, for an hour alone, said as one he cleared.
        told([Object.assign({}, one, { putOff: true })]);
        told([one]);
        // Served ringing from here on, as the daemon serves an ask it
        // holds no longer: the one alike is quiet by the record here.
        const alike = stuck("LIVE01 blocked-6", one.sum, at - 1000, true);
        told([alike]);
        const anew = stands(alike.known);
        const visits = root.visits.length;
        Sessions.wantsLeave(Object.assign({}, Sessions.wantsLeft, { GONE99: {
            known: "GONE99 blocked-1", kind: "blocked", at: at, mark: "", cleared: true,
            told: false } }));
        Sessions.clearsTell("He cleared it.");
        Sessions.clearsTell("He cleared it.");
        const tellings = [root.visits.length - visits, Sessions.wantsLeft.GONE99?.told];
        const other = stuck("LIVE01 blocked-7", "b2b2b2b2b2b2b2b2", Date.now() + 60000, true);
        told([other]);
        const changed = stands(other.known).concat([Sessions.wantReturned("live01"),
            Sessions.wantsLeft.LIVE01 === undefined]);
        Sessions.wantsLeave({});
        const held = Sessions.clearWant("live01", other.known);
        Sessions.wantUncleared("live01", other.known, held);
        const undone = stands(other.known).concat([Sessions.wantsLeft.LIVE01 === undefined]);
        const carried = Sessions.wantsCarry([
            `cleared ${at} want:LIVE01:blocked:${other.since}`, "look:harbour", "desktop:9"]);
        const carriedIn = stands(other.known).concat([carried,
            [Sessions.wantsLeft.LIVE01?.cleared, Sessions.wantsLeft.LIVE01?.told,
                Sessions.clearsOwedAwake, Sessions.wantsOwedAwake]]);
        // The daemon, holding as many as it keeps for later, answers the
        // shell's own asking for it later-full. Only his own press lets
        // an ask go for that (wantUnkept): the record keeps this one in
        // Later, ringing nothing, and the journal says what the daemon
        // answered (sessions-heard.sh).
        Sessions.wantsHeard("LIVE01", other.known, { error: { code: "later-full", most: 64 } });
        const full = stands(other.known);
        // Its session asks it no more before the record is emptied: let
        // go while the ask stood, the one carried was said back as
        // asking something new, which nothing here asked.
        told(null);
        Sessions.wantsLeave({});
        Sessions.wantsReturned = {};
        Sessions.rung = rungWas;
        expect("an ask he clears is kept cleared and owed its telling, by its name, kind and "
            + "the daemon's sum of it, and none of its words",
            kept?.known === one.known && kept?.kind === "blocked" && kept?.sum === one.sum
                && kept?.cleared === true && kept?.told === false
                && !JSON.stringify(kept).includes("road"),
            JSON.stringify(kept));
        expect("it leaves what needs him for those cleared, never those saved, rings "
            + "nothing, and stays out, quiet though served ringing, as its session asks "
            + "the same under another name",
            JSON.stringify([stood, cleared, anew]) === JSON.stringify([[true, [], false, 0],
                [false, [one.known], false, 0], [false, [alike.known], false, 0]]),
            JSON.stringify([stood, cleared, anew]));
        expect("its session awake and in reach is owed its telling now, one listed nowhere "
            + "is not, and the telling is no going there of his and marks none told unput",
            JSON.stringify([owed, tellings]) === JSON.stringify([["LIVE01", true, false],
                [0, false]]),
            JSON.stringify([owed, tellings]));
        expect("one whose machine is out of reach, its want riding nothing, is told nothing "
            + "and promised no telling at the close",
            JSON.stringify(away) === JSON.stringify([0, false, 0]), JSON.stringify(away));
        expect("one that asks something new needs him again and rings, said back as one he "
            + "cleared, and the record lets it go",
            JSON.stringify(changed) === JSON.stringify([true, [], false, 1, "cleared", true]),
            JSON.stringify(changed));
        expect("his u puts the record back as it was, and the ask needs him again",
            JSON.stringify(undone) === JSON.stringify([true, [], false, 1, true]),
            JSON.stringify(undone));
        expect("an ask Agents' row held is carried into those saved for later, none "
            + "cleared and its session owed no telling, out of what needs him, and the "
            + "names of no ask are given back",
            JSON.stringify(carriedIn) === JSON.stringify([false, [], true, 1,
                ["look:harbour", "desktop:9"], [undefined, undefined, "", ""]]),
            JSON.stringify(carriedIn));
        expect("one carried in that the daemon, full, answers it keeps none of stays in "
            + "Later by the record here alone and rings nothing",
            JSON.stringify(full) === JSON.stringify([false, [], true, 1]), JSON.stringify(full));
    }

    // His u takes back the one clearing it names (a council,
    // 2026-12-18). One d that cleared two things a session asks is
    // undone as its entries ran, and the first undone stays so: put
    // back as the record of its session stood before each, the second
    // undoing laid the first's clearing down again, owed its telling.
    // A clearing the daemon holds for its hour as it is taken back
    // reads as saved until the daemon lets go, and then says nothing of
    // having changed: it was never saved. One he saved is cleared from
    // Later by bringing it back alone, its hour asked once the daemon's
    // records say it saved no more, since an hour asked before that is
    // read as a saving (wants.rs); his u saves it again as it was. And
    // a clear of a name its session asks no more, or of none, writes
    // nothing and owes nothing (the forgetting stage reads what the
    // daemon was asked of each).
    function aClearIsTakenBackByItsName() {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const since = new Date(Date.now() - 3000).toISOString();
        const asks = (known, kind, sum) => ({ known: known, wants: kind, since: since,
            rings: false, putOff: false, said: "no road on", sum: sum });
        const off = (ask, later) => Object.assign({}, ask, { putOff: true },
            later ? { later: true } : {});
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const cleared = () => Sessions.clearedAsks.map(each => each.one.known);
        const stuck = asks("LIVE01 blocked-8", "blocked", "c3c3c3c3c3c3c3c3");
        const open = asks("LIVE01 question-8", "question", "d4d4d4d4d4d4d4d4");
        told([stuck, open]);
        const none = [Sessions.clearWant("live01", "LIVE01 blocked-0"),
            Sessions.clearWant("live01", ""), Sessions.wantsLeft.LIVE01 === undefined];
        const one = Sessions.clearWant("live01", stuck.known);
        const two = Sessions.clearWant("live01", open.known);
        const both = cleared();
        Sessions.wantUncleared("live01", stuck.known, one);
        const half = [cleared(), Sessions.clearsOwedAwake];
        Sessions.wantUncleared("live01", open.known, two);
        const neither = [cleared(), Sessions.clearsOwedAwake,
            Sessions.wantsLeft.LIVE01 === undefined];
        // Held by the daemon's hour as his u takes the clearing back.
        const held = Sessions.clearWant("live01", stuck.known);
        told([off(stuck, false), open]);
        Sessions.wantUncleared("live01", stuck.known, held);
        const heldYet = Sessions.wantSaved("live01", stuck.known);
        told([stuck, open]);
        const letGo = [heldYet, Sessions.wantSaved("live01", stuck.known),
            Sessions.wantReturned("live01")];
        // Saved, then cleared from Later, and that taken back.
        Sessions.putOffWant("live01", open.known);
        told([stuck, off(open, true)]);
        const saved = Sessions.wantsLeft.LIVE01;
        const fromLater = Sessions.clearWant("live01", open.known);
        const there = [Sessions.wantSaved("live01", open.known), cleared(),
            Sessions.wantsAgain[open.known]];
        told([stuck, open]);
        const asked = Sessions.wantsAgain[open.known];
        told([stuck, off(open, false)]);
        Sessions.wantUncleared("live01", open.known, fromLater);
        const again = [Sessions.wantSaved("live01", open.known), cleared(),
            JSON.stringify(Sessions.wantsLeft.LIVE01) === JSON.stringify(saved)];
        told(null);
        Sessions.wantsLeave({});
        Sessions.wantsReturned = {};
        Sessions.rung = rungWas;
        expect("a clear of a name its session asks no more, or of none, gives nothing to "
            + "take back and writes nothing",
            JSON.stringify(none) === JSON.stringify([null, null, true]), JSON.stringify(none));
        expect("his u on the first of two he cleared of one session takes that one back "
            + "alone, and on the second leaves neither cleared and no telling owed",
            JSON.stringify([both, half, neither]) === JSON.stringify([[stuck.known, open.known],
                [[open.known], "LIVE01"], [[], "", true]]),
            JSON.stringify([both, half, neither]));
        expect("a clearing taken back while the daemon holds it for its hour reads as saved "
            + "until the daemon lets go, and is back then saying nothing of having changed",
            JSON.stringify(letGo) === JSON.stringify([true, false, ""]), JSON.stringify(letGo));
        expect("one he saved is cleared from Later with no hour asked until the daemon's "
            + "records say it saved no more, and his u saves it again as it was",
            JSON.stringify([there, asked, again]) === JSON.stringify([
                [false, [open.known], undefined], "LIVE01", [true, [], true]]),
            JSON.stringify([there, asked, again]));
    }

    // The harness keeps every ask of a kind under one want and says the
    // topmost, so an ask answered gives the want back to the one beneath
    // it, which the daemon serves under that ask's own name. The bell
    // rings for an ask raised after every one it has heard of that want,
    // and for nothing as one comes up from beneath: he has just answered
    // there, and a pile of held calls he works through rang once, as it
    // did while they shared a name. Each is told by the count of its
    // raising (`answers.raised`), which the harness counts on across
    // its session's every want and from the clock at each start, so a
    // later raising always counts higher. Each is named as the daemon
    // names it, by its raising where it says one and else by a mark of
    // what it asks. A raising told once is the same ask under whatever
    // name it is served, so it rings no second time: the daemon has
    // changed how it names an ask, and a shell kept up beside a daemon
    // started again rang once more for every ask standing (a council,
    // 2026-12-12). So one raising is told here under a mark, as an
    // older daemon named it, then under another mark and then under
    // the daemon's name now, which is the shell's own for a raising:
    // told under that name first, a break in what the shell keeps of a
    // raising would pass. One that says no count rings as any new ask does,
    // and one told again rings no second time. What rang for nothing
    // says so in the journal (sessions-heard.sh).
    //
    // The same call asked anew under a later raising is another ask and
    // rings, and one raised between the two comes up from beneath it
    // for nothing. And a want that began before the shell did, whose
    // asks all bear its stamp: the one standing as the shell began rings
    // for nothing, as ever, and one raised over it since rings, being
    // told by a raising after one heard here; one of its asks that
    // comes up from beneath after that rings for nothing and says no
    // line, having stood before the shell. The ask beneath is heard
    // whether it rings here or not: with it one the daemon serves as
    // put off, the one raised over it rang for nothing and left no
    // line, a raising being heard only of what rang (the same council).
    //
    // The notice of the ask that rang stands through its other names:
    // kept by the daemon's name, it was taken back at the first of
    // them, the ask standing and he not yet at its window (a council,
    // 2026-12-12). From beneath is asked of what went by the bell: an
    // ask raised over another that was only heard, being put off, and
    // then went leaves the one beneath to ring. An ask that offers no
    // answers is heard as the floor of its want, so one with answers
    // raised over a kept one from before the shell rings. One silenced
    // as from beneath and named anew says no second line. And what a
    // record leads with is heard as what stands beside it is: put off
    // and old, the one raised over it rings. Last, the line for an ask
    // he put off is asked of by its raising as the bell is: one that
    // rang, put off after and named anew says none, and one that was
    // put off before it could ring says it once and no second time
    // as it is named anew (sessions-heard.sh counts the line), told
    // under a mark first and under its raising after, as a daemon
    // started again names it: told under the raising first, the name
    // was the raising and nothing held the line to be kept by both.
    //
    // An ask goes by the bell whether it rings or not: one told while
    // the window with his keys shows its session rings for nothing,
    // and one of its want that comes up from beneath it, his keys
    // elsewhere by then, rings for nothing too and says so. Kept only
    // of what rang, a pile he worked through in its window rang once
    // for each as it came up (a council, 2026-12-12). The notice goes
    // with its ask: one come up from beneath an ask that rang is no
    // notice of its own. And the line for an ask he put off follows
    // the bell on an old want: one raised over an ask heard here
    // would have rung, so held as put off it says its line, where
    // asked by its want's stamp alone it left none.
    function bellLeavesWhatCameUpFromBeneath(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const now = new Date().toISOString();
        const ask = (mark, raised, pile = "pile") => ({
            known: `LIVE01 approval@${pile} `
                + (raised === null ? `asks:${mark}` : `raised:${raised}`),
            wants: "approval",
            since: ["pile", "fresh", "keys"].includes(pile) ? now : "2000-01-01T00:00:00.000Z",
            rings: true, putOff: false, said: `Allow ${mark}?`,
            answers: Object.assign({ want: `approval@${pile}`, own: false, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] },
                raised === null ? {} : { raised: raised }) });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const before = bells();
        const keysWere = Niri.current;
        const marked = (mark, raised) => Object.assign(ask(mark, raised),
            { known: `LIVE01 approval@pile asks:${mark}` });
        const quiet = one => Object.assign(one, { rings: false, putOff: true });
        const left = quiet(ask("left", 3, "off"));
        const noticed = [];
        const heard = [ask("second", 8), ask("first", 7), marked("third", 9),
            marked("reworded", 9), ask("third", 9),
            ask("uncounted", null), ask("second", 8), ask("second", 12),
            ask("between", 10), ask("stood", 3, "old"), ask("over", 4, "old"),
            ask("under", 2, "old"), left, ask("after", 4, "off")].map(one => {
            told([one]);
            noticed.push([Sessions.ringing === live, Sessions.key(live)]);
            return bells() - before;
        });
        expect("the notice of an ask that rang stands, by its raising, through each other "
            + "name the daemon serves it under",
            JSON.stringify(noticed.slice(2, 5)) === JSON.stringify([2, 3, 4].map(() =>
                [true, "LIVE01 approval@pile raised:9"])),
            JSON.stringify(noticed.slice(2, 5)));
        expect("an ask come up from beneath one that rang is no notice in its place: the "
            + "notice is the record's own again",
            JSON.stringify(noticed[8]) === JSON.stringify([false, "LIVE01 question-1"]),
            JSON.stringify(noticed[8]));
        // What stands in a record's own place, told as the daemon tells
        // a record anew.
        const led = one => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [Object.assign({}, first, one, { also: [] })] }));
        const keptSince = "2000-01-02T00:00:00.000Z";
        const kept = { known: "LIVE01 kept-1", wants: "approval", since: keptSince,
            rings: true, putOff: false, said: "Stopped", answers: null };
        const overKept = Object.assign(ask("overkept", 5), { since: keptSince,
            known: `LIVE01 approval@${keptSince} raised:5` });
        overKept.answers.want = `approval@${keptSince}`;
        const rangThen = ask("rangthen", 30, "fresh");
        const named = (one, mark) => Object.assign({}, one,
            { known: `LIVE01 approval@fresh asks:${mark}` });
        // Put off as his key keeps it, with the marks of what it said
        // and offered, which hold an ask of its kind that says and
        // offers the same to be it, and asked for already, as his key
        // had. So each that follows says its words: one kept with
        // nothing it was weighed by is held to its name alone.
        const putOff = () => {
            Sessions.wantsAgain = { [rangThen.known]: "LIVE01" };
            Sessions.wantsLeave(WantsLeft.left({}, "LIVE01", rangThen, Date.now()));
        };
        const anew = (mark, raised, pile) => Object.assign(ask(mark, raised, pile),
            { said: rangThen.said });
        const more = [() => told([quiet(ask("above", 20, "fresh"))]),
            () => told([ask("below", 15, "fresh")]), () => told([kept]),
            () => told([overKept]), () => told([marked("first", 7)]),
            () => led(quiet(ask("led", 3, "led"))), () => led(ask("ledover", 4, "led")),
            () => {
                Niri.current = live.window.id;
                told([ask("shown", 40, "keys")]);
            },
            () => {
                Niri.current = keysWere;
                told([ask("beneath", 35, "keys")]);
            },
            () => told([rangThen]), putOff, () => told([named(rangThen, "rangthen")]),
            () => told([named(anew("hushed", 31, "fresh"), "hushed")]),
            () => told([anew("hushed", 31, "fresh")]),
            () => told([anew("oldover", 5, "old")])]
            .map(step => {
                step();
                return bells() - before;
            });
        told(null);
        Sessions.wantsLeave({});
        Sessions.rung = rungWas;
        expect("the bell rings for one beneath an ask that was only heard and went; for "
            + "nothing for an old ask that offers no answers, then for one with answers "
            + "raised over it; for nothing for one silenced as from beneath and named "
            + "anew; for one raised over an old ask its record led with, put off; for "
            + "nothing for one told while the window with his keys shows it, nor for one "
            + "come up from beneath that with his keys elsewhere; and once for a new one "
            + "that is then put off, named anew and followed by that ask raised anew, told "
            + "under a mark and then by its raising, and by one raised over an old ask",
            JSON.stringify(more) === "[6,7,7,8,8,8,9,9,9,10,10,10,10,10,10]",
            JSON.stringify(more));
        expect("the bell rings for an ask raised after those heard of its want, for nothing "
            + "for that raising under two other names, for one that says no count, and for "
            + "nothing as one comes up from beneath or is told again; then for the same "
            + "call asked anew under a later raising and for nothing as one raised between "
            + "comes up; for nothing for one of a want older than the shell, for one raised "
            + "over that since and for nothing as another of it comes up from beneath; and "
            + "for nothing for one of an old want served as put off, then for one raised "
            + "over that",
            JSON.stringify(heard) === "[1,1,2,2,2,3,3,4,4,4,5,5,5,6]", JSON.stringify(heard));
    }

    // A harness keeps what its session asks through a start and says it
    // again under the stamp it had, counted from that start's clock: its
    // record leaves for some seconds and comes back under a new name
    // and a higher count. That read as an ask raised over what was
    // heard, so an approval asked at 10:30Z, before the shell began,
    // reached the sound at 12:53Z as its cloud machine took a new
    // harness, and every ask standing on a machine would at each such
    // start (K205V7's read at home, 2026-12-16). Its want and a count
    // only another start puts so far past the one that went by tell it
    // for an ask said again (WantRaisings.js's wantAgain): it rings
    // for nothing, and the notice of one that rang goes on to its new
    // count. An ask worded the same that the same start raises, a few
    // counts on, rings as ever.
    //
    // Whatever it sums to: told by its sum too, an ask whose bell was
    // held came back at each start to be judged again, and two rang
    // hours after they began (his desktop, 2026-12-16). A bell held
    // is spent as one rung is, so one held behind the lock and said
    // again by a start, his screen unlocked by then, makes no sound.
    // Where what a start says again sums otherwise than what went by,
    // the journal is told both sums. And an ask whose want never went
    // by the bell, of a sum that did under another want of its kind,
    // is judged as any new ask is, the journal told both wants: a
    // want is named by its start, which is the harness's to keep
    // (sessions-heard.sh counts each line). Where that one sounds it
    // is a pain of the bell's own, said in fixed words for the
    // machine's count: he is rung again for an act he heard, or, its
    // first bell held behind the lock, hears now what was asked then
    // (WantMoves.js's pain). One held itself says no pain: he heard
    // nothing twice.
    function bellLeavesWhatAStartSaysAgain(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const now = new Date().toISOString();
        const started = 1797417048910;
        const restarted = 1797425627088;
        const ask = (pile, raised, sum) => ({
            known: `LIVE01 approval@${pile} raised:${raised}`, wants: "approval",
            since: pile === "stood" ? "2000-01-03T00:00:00.000Z" : now,
            rings: true, putOff: false, said: `Allow ${pile}?`, sum: sum,
            answers: { want: `approval@${pile}`, own: false, raised: raised, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const before = bells();
        const noticed = [];
        const heard = [[ask("stood", started, "717057cbada7d7c5")], null,
            [ask("stood", restarted, "717057cbada7d7c5")],
            [ask("anew", started, "0123456789abcdef")], null,
            [ask("anew", restarted, "0123456789abcdef")],
            [ask("anew", restarted + 2, "0123456789abcdef")]].map(also => {
            told(also);
            noticed.push([Sessions.ringing === live, Sessions.key(live)]);
            return bells() - before;
        });
        const later = restarted + 3600000;
        const locked = also => {
            Sessions.behindTheLock = true;
            told(also);
            Sessions.behindTheLock = false;
            Sessions.lockLetGo = true;
        };
        const spent = [() => told(null),
            () => told([ask("anew", later, "13579bdf02468ace")]),
            () => locked([ask("locked", started, "aaaaaaaaaaaaaaa1")]), () => told(null),
            () => told([ask("locked", restarted, "aaaaaaaaaaaaaaa2")]), () => told(null),
            () => told([ask("moved", restarted, "0123456789abcdef")]), () => told(null),
            () => told([ask("shifted", restarted, "aaaaaaaaaaaaaaa1")]), () => told(null),
            () => locked([ask("hushed", restarted, "0123456789abcdef")])].map(step => {
            step();
            return bells() - before;
        });
        told(null);
        Sessions.rung = rungWas;
        expect("the bell rings for nothing as a later start says an ask that rang again "
            + "under another sum, nor for one held behind the lock, nor as a start says "
            + "that one again under another sum with his screen unlocked; and once for an "
            + "ask of a want that never went by the bell, though its sum did under another, "
            + "whether that one's bell rang or was held behind the lock; and for nothing "
            + "for such a one that comes behind the lock itself",
            JSON.stringify(spent) === "[2,2,2,2,2,2,3,3,4,4,4]", JSON.stringify(spent));
        expect("the bell rings for nothing for an ask that stood before the shell, nor as its "
            + "session's harness, started again, says it under a new count; once for a new "
            + "ask and for nothing as a start says that one again; and again for one worded "
            + "the same that the same start raises after it",
            JSON.stringify(heard) === "[0,0,0,1,1,1,2]", JSON.stringify(heard));
        const rangAt = at => JSON.stringify([true, `LIVE01 approval@anew raised:${at}`]);
        expect("the notice of an ask that rang goes on to the count a start gives that ask",
            JSON.stringify(noticed[3]) === rangAt(started)
                && JSON.stringify(noticed[5]) === rangAt(restarted),
            JSON.stringify([noticed[3], noticed[5]]));
    }

    // A panel taken back unanswered left a bare approval at its own
    // start, with no answers or count. It rang again, even where the
    // first bell had been held. Another start is a new ask.
    function bellLeavesTheBareApproval(bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const before = bells();
        const now = Date.now();
        const bare = offset => {
            const since = new Date(now + offset).toISOString();
            return { known: `LIVE01 approval@${since}`, wants: "approval", since: since,
                rings: true, putOff: false, said: "No answer", answers: null };
        };
        const panel = offset => {
            const one = bare(offset);
            return Object.assign({}, one, { known: one.known + " raised:7", said: "Allow?",
                answers: { want: `approval@${one.since}`, raised: 7, own: false,
                    choices: [{ value: "yes", label: "Yes" }] } });
        };
        const told = one => {
            Sessions.wantsKind.said(JSON.stringify({ id: "all",
                changed: [one === null ? first : Object.assign({}, first, one, { also: [] })] }));
            return bells() - before;
        };
        const heard = [told(panel(0)), told(null), told(bare(0)), told(bare(1))];
        Sessions.behindTheLock = true;
        heard.push(told(panel(2)));
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        heard.push(told(bare(2)));
        told(null);
        Sessions.rung = rungWas;
        expect("a bare approval at the panel's start spends no second bell, rung or held, "
            + "but one a millisecond later rings",
            JSON.stringify(heard) === "[1,1,1,2,2,2]", JSON.stringify(heard));
    }

    // An ask he answered from the launcher, or in a window that shows
    // its session, and that its session then says again, under the
    // count it had or a later start's, makes no sound and puts no
    // notice up: he has been brought to it, so what the bell last rang
    // for is let go (Sessions.qml's visit and onStoppedChanged). Kept
    // on, it named the raising he answered, and the notice came back
    // with the ask (read from the source for CIF389, 2026-12-17; no
    // desktop had shown it). One he never answered keeps its notice,
    // through a start (above) and as its record leaves and is back
    // with him elsewhere. sessions-heard.sh counts each line.
    function noticeLeavesWhatHeAnswered(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const keysWere = Niri.current;
        const now = new Date().toISOString();
        const started = 1797417048910;
        const restarted = 1797425627088;
        const ask = (pile, raised) => ({
            known: `LIVE01 approval@${pile} raised:${raised}`, wants: "approval", since: now,
            rings: true, putOff: false, said: `Keep ${pile}?`,
            sum: pile === "answered" ? "ccccccccccccccc1" : "ccccccccccccccc2",
            answers: { want: `approval@${pile}`, own: false, raised: raised, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const again = also => {
            told(null);
            told(also);
        };
        const before = bells();
        // Each step: an ask rings and its notice is up; he answers it
        // from the launcher; its session says it again under the count
        // it had, and then at a later start; another rings; its record
        // leaves and is back with his keys elsewhere; and it leaves and
        // is back while its own window has his keys.
        const stood = [() => told([ask("answered", started)]),
            () => Sessions.visit("live01"),
            () => again([ask("answered", started)]),
            () => again([ask("answered", restarted)]),
            () => again([ask("watched", started)]),
            () => again([ask("watched", started)]),
            () => {
                told(null);
                Niri.current = live.window.id;
                told([ask("watched", started)]);
            }].map(step => {
            step();
            return [bells() - before, Sessions.ringing === live];
        });
        Niri.current = keysWere;
        told(null);
        Sessions.rung = rungWas;
        expect("an ask he answered from the launcher puts no notice up and rings for nothing "
            + "as its session says it again, under the count it had or a later start's; "
            + "one he never answered keeps its notice as its record leaves and is back, "
            + "but for one that is back while its own window has his keys",
            JSON.stringify(stood)
                === "[[1,true],[1,false],[1,false],[1,false],[2,true],[2,true],[2,false]]",
            JSON.stringify(stood));
    }

    // An answer of his that its session took nothing of leaves him
    // believing an ask ended that still stands: said again by a start,
    // as one carried to another machine is, it rang for nothing and put
    // no notice up, so its session stayed held on him unknown (VV0WMB's
    // ruling, 2026-12-17). Told of that answer by the launcher
    // (Sessions.qml's answerTurned), the bell rings once for the ask
    // as it stands, then or when it next comes, and its notice says it
    // is back and why, also where it is back at the very count it had,
    // which he was rung for before he answered. Once for each answer
    // turned back: a second answer to that ask, turned back in its
    // turn, rings too, news after a new act of his (DM2UB0's word,
    // 2026-12-18), and one whose word comes late, given before one
    // weighed on that row, rings for nothing. One that says no moment
    // rings. Nor is there a second bell where the ask, raised anew,
    // came to the bell by itself before the word of the answer did;
    // nor any where the launcher was open and said so at its foot, or
    // the window with his keys shows its session. Held behind the lock
    // it is held as any bell is, its notice up. sessions-heard.sh
    // counts each line.
    function bellRingsOnceForAnAnswerTurnedBack(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const keysWere = Niri.current;
        const now = new Date().toISOString();
        const started = 1797417048910;
        const restarted = 1797425627088;
        const words = { askBack: "back", askBackBecause: "back: {why}" };
        // Each pile is a want of its own that no case before this one
        // raised, under a sum of its own, so that nothing here is
        // judged as an ask come back under another want or sum.
        const piles = ["carried", "early", "anew", "same", "foot", "keys", "lock"];
        const asks = (pile, raised) => [{ wants: "approval", since: now, rings: true,
            putOff: false, said: `Carry ${pile}?`,
            sum: `eeeeeeeeeeeeeee${piles.indexOf(pile)}`,
            known: `LIVE01 approval@back-${pile} raised:${raised}`,
            answers: { want: `approval@back-${pile}`, raised: raised, own: false, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } }];
        const served = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        // When he gave an answer, the `nth` of this case.
        const gave = nth => new Date(started + nth * 1000).toISOString();
        const turned = (pile, word) =>
            Sessions.answerTurned("live01", `approval@back-${pile}`, word);
        // The word of an answer turned back, heard while its ask stands
        // nowhere, and then the ask.
        const turnedThen = (pile, word) => {
            served(null);
            turned(pile, word);
            served(asks(pile, started));
        };
        const before = bells();
        // Each step: an ask rings; he answers it from the launcher; a
        // start says it again; its session's word that it took nothing
        // of his answer comes; he answers again; that answer is turned
        // back too, and a start says the ask again; he is at its
        // session, and the word of an answer he gave before those two
        // comes late; one that says no moment is turned back
        // before its ask stands; an ask raised anew rings by itself,
        // and the word of the answer comes after; one rings, he
        // answers it, and it is back at the count it had; one the
        // launcher, open, said at its foot; one with his keys in its
        // window; and one behind the lock.
        const stood = [() => served(asks("carried", started)),
            () => Sessions.visit("live01"),
            () => served(asks("carried", restarted)),
            () => turned("carried", { why: "it is moving", open: false, at: gave(2) }),
            () => Sessions.visit("live01"),
            () => turned("carried", { why: "", open: false, at: gave(3) }),
            () => served(asks("carried", restarted + 3600000)),
            () => {
                Sessions.visit("live01");
                turned("carried", { why: "late", open: false, at: gave(1) });
            },
            () => turnedThen("early", { why: "", open: false }),
            () => {
                served(null);
                served(asks("anew", started));
            },
            () => turned("anew", { why: "asked anew", open: false, at: gave(4) }),
            () => {
                served(null);
                served(asks("same", started));
            },
            () => Sessions.visit("live01"),
            () => turnedThen("same", { why: "", open: false, at: gave(5) }),
            () => turnedThen("foot", { why: "", open: true, at: gave(6) }),
            () => {
                Niri.current = live.window.id;
                turnedThen("keys", { why: "", open: false, at: gave(7) });
                Niri.current = keysWere;
            },
            () => {
                Sessions.behindTheLock = true;
                turnedThen("lock", { why: "", open: false, at: gave(8) });
                Sessions.behindTheLock = false;
                Sessions.lockLetGo = true;
            }].map(step => {
            step();
            return [bells() - before, Sessions.ringing === live,
                Sessions.turnSaid(live, words)];
        });
        const rows = Object.keys(Sessions.turnRows).sort()
            .map(row => [row.replace(` ${now}`, ""), Sessions.turnRows[row]]);
        const counts = JSON.stringify(["all", "rang", "held", "back"]
            .map(part => Sessions.turnCounts[part]));
        served(null);
        Sessions.turnsKeep({});
        Sessions.rung = rungWas;
        expect("an ask standing again because its session took nothing of his answer rings "
            + "once and its notice says it is back, with the why its session gave, heard "
            + "as the ask stands, before it does or as it is back at the count he was rung "
            + "for; once more for a second answer to it turned back, and for nothing for "
            + "one given before those, told late; all the same for one that says no "
            + "moment; never a second time for an ask raised anew that rang by itself, "
            + "whose notice then says why it is back; for nothing where the launcher said "
            + "it or his keys are in its window; and held behind the lock with its notice up",
            JSON.stringify(stood) === JSON.stringify([[1, true, ""], [1, false, ""],
                [1, false, ""], [2, true, "back: it is moving"], [2, false, ""],
                [3, true, "back"], [3, true, "back"], [3, false, ""], [4, true, "back"],
                [5, true, ""], [5, true, "back: asked anew"], [6, true, ""], [6, false, ""],
                [7, true, "back"], [7, false, ""], [7, false, ""], [7, true, "back"]]),
            JSON.stringify(stood));
        const row = (pile, nth) => [`LIVE01 approval@back-${pile} ${gave(nth)}`, 1];
        expect("each answer turned back is kept by its row and when he gave it, none for one "
            + "that says no moment, and the journal counts those heard, those the bell "
            + "rang for, those it was held for and the one given before one weighed",
            JSON.stringify(rows) === JSON.stringify([row("anew", 4), row("carried", 1),
                row("carried", 2), row("carried", 3), row("foot", 6), row("keys", 7),
                row("lock", 8), row("same", 5), ["answers let go are weighed", 1]])
                && counts === JSON.stringify([9, 4, 1, 1]),
            JSON.stringify([rows, counts]));
    }

    // An answer of his the agents daemon kept and then let go, his yes
    // grown old, the node refusing it or its session turning it back,
    // leaves him as one turned back does: the ask is served again at
    // the raising it had, saying when he answered and why the answer
    // could not be given, and that raising went by the bell before, so
    // it stood again silent (VV0WMB's ruling, 2026-12-17). The bell
    // rings once for it, told by the daemon's word for the why's kind
    // and by none of its sentence, and its notice says his answer could
    // not be given and why. Once for each answer let go, however often
    // its record leaves and comes back: a second answer to its row let
    // go rings too, news after a new act of his (DM2UB0's word,
    // 2026-12-18), and one the daemon serves late, no newer than one
    // weighed on that row, rings for nothing. Nor does the daemon's
    // telling of a turning back its session's own word rang for, or
    // that word after the daemon's. One of no kind rings all the same.
    // One whose ask changed is another asking, left to the bell's own
    // road. Nothing where the window with his keys shows its session;
    // held behind the lock as any bell is. One whose ask rang and was
    // answered with no visit here rings too: that bell was before his
    // answer, and this is after it. One that stands so as the
    // first shell to weigh them begins rings for nothing, and the file
    // says from then that a shell weighs them; one a later shell finds
    // standing that the file does not hold was let go while no shell
    // stood, and rings (DM2UB0's term, 2026-12-17). sessions-heard.sh
    // counts each line.
    function bellRingsOnceForAnAnswerLetGo(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const keysWere = Niri.current;
        const now = new Date().toISOString();
        const raised = 1797417048910;
        const words = { askBack: "back: {why}", askBackBecause: "back: {why}",
            askLetGo: "gone", askLetGoBecause: "gone: {why}" };
        // Each pile is the first thing LIVE01 asks, which alone the
        // daemon says an answer let go of: a want of its own that no
        // case before this one raised, under a sum of its own.
        const piles = ["stood", "down", "aged", "plain", "changed", "worded", "daemon", "keys",
            "lock", "far"];
        const before = "2000-01-05T00:00:00.000Z";
        const asks = (pile, gone) => Object.assign({}, first, { wants: "approval",
            since: piles.indexOf(pile) < 2 ? before : now, rings: true,
            putOff: false, said: `Let ${pile} go?`,
            sum: `fffffffffffffff${piles.indexOf(pile)}`,
            known: `LIVE01 approval@gone-${pile} raised:${raised}`,
            answers: { want: `approval@gone-${pile}`, raised: raised, own: false, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } },
            gone ?? {});
        const served = record => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [record] }));
        const letGo = (at, why, by) => Object.assign({ answeredAt: at, answerRefused: why },
            by === "" ? {} : { answerRefusedBy: by });
        // It rings, he answers it from the launcher, and the daemon
        // serves it no more while his answer is kept.
        const answered = pile => {
            served(asks(pile));
            Sessions.visit("live01");
            served(first);
        };
        // A shell's start: the daemon's first whole answer to it.
        const began = pile => {
            Sessions.wantsKind.answered = false;
            served(asks(pile, letGo(1797420000000, "your yes grew old", "aged")));
        };
        const countsWere = Sessions.turnCounts;
        const rang = bells();
        Sessions.turnsKeep({});
        const stood = [() => began("stood"),
            () => {
                served(first);
                began("down");
            },
            () => served(asks("aged")),
            () => Sessions.visit("live01"),
            () => served(first),
            () => served(asks("aged", letGo(1797420000000, "your yes grew old", "aged"))),
            () => {
                served(first);
                served(asks("aged", letGo(1797420000000, "your yes grew old", "aged")));
            },
            () => {
                Sessions.visit("live01");
                served(first);
                served(asks("aged", letGo(1797420000001, "", "node")));
            },
            () => {
                served(first);
                served(asks("aged", letGo(1797420000001, "", "node")));
            },
            () => {
                Sessions.visit("live01");
                served(first);
                served(asks("aged", letGo(1797419999999, "your yes grew old", "aged")));
            },
            () => {
                answered("plain");
                served(asks("plain", letGo(1797420000000, "the node said no", "")));
            },
            () => {
                answered("changed");
                served(asks("changed", letGo(1797420000000, "it changed", "reworded")));
            },
            () => {
                answered("worded");
                Sessions.answerTurned("live01", "approval@gone-worded",
                    { why: "it moved", open: false, at: "2026-12-17T10:00:00.000Z" });
                served(asks("worded", letGo(1797420000000, "it moved", "turned")));
            },
            () => {
                served(first);
                served(asks("worded", letGo(1797420000000, "it moved", "turned")));
            },
            () => {
                answered("daemon");
                served(asks("daemon", letGo(1797420000000, "it moved", "turned")));
            },
            () => Sessions.answerTurned("live01", "approval@gone-daemon",
                { why: "it moved", open: false, at: "2026-12-17T10:00:00.000Z" }),
            () => {
                answered("keys");
                Niri.current = live.window.id;
                served(asks("keys", letGo(1797420000000, "your yes grew old", "aged")));
                Niri.current = keysWere;
            },
            () => {
                answered("lock");
                Sessions.behindTheLock = true;
                served(asks("lock", letGo(1797420000000, "your yes grew old", "aged")));
                Sessions.behindTheLock = false;
                Sessions.lockLetGo = true;
            },
            () => {
                served(asks("far"));
                served(first);
                served(asks("far", letGo(1797420000000, "your yes grew old", "aged")));
            }].map(step => {
            step();
            return [bells() - rang, Sessions.ringing === live,
                Sessions.turnSaid(live, words)];
        });
        const rows = Object.keys(Sessions.turnRows).sort()
            .map(row => [row.replace(` ${now}`, "").replace(` ${before}`, " before")
                .replace("LIVE01 approval@gone-", ""), Sessions.turnRows[row]]);
        const counts = Object.keys(countsWere)
            .map(part => Sessions.turnCounts[part] - countsWere[part]);
        served(first);
        Sessions.turnsKeep({});
        Sessions.turnsPaired = {};
        Sessions.rung = rungWas;
        expect("an ask standing again because the agents daemon let his answer go rings "
            + "once and its notice says his answer could not be given, with the why; for "
            + "nothing as its record leaves and comes back; once more for a second answer "
            + "to it let go, with no why, and for nothing as that one comes back or for "
            + "one given before it, served late; for nothing for one whose ask changed, "
            + "for the daemon's telling of a turning back "
            + "its session's word rang for or that word after the daemon's, where his "
            + "keys are in its window or for one standing as the first shell to weigh "
            + "them begins; all the same for one of no kind and for one a later shell "
            + "finds let go while none stood; held behind the lock with its notice up; "
            + "and once more for one that rang and was answered with no visit here",
            JSON.stringify(stood) === JSON.stringify([[0, false, ""],
                [1, true, "gone: your yes grew old"], [2, true, ""], [2, false, ""],
                [2, false, ""], [3, true, "gone: your yes grew old"],
                [3, true, "gone: your yes grew old"], [4, true, "gone"], [4, true, "gone"],
                [4, false, ""], [6, true, "gone: the node said no"], [7, false, ""],
                [9, true, "back: it moved"], [9, true, "back: it moved"],
                [11, true, "gone: it moved"], [11, true, "gone: it moved"], [12, false, ""],
                [13, true, "gone: your yes grew old"],
                [15, true, "gone: your yes grew old"]]),
            JSON.stringify(stood));
        expect("each answer let go is kept by its row and when he gave it, as is one its "
            + "session's word told of, and the journal counts those weighed, those of no "
            + "kind, those no newer than one weighed on their row and those that stood as "
            + "the shell began",
            JSON.stringify(rows) === JSON.stringify([["aged 1797419999999", 1],
                ["aged 1797420000000", 1], ["aged 1797420000001", 1],
                ["daemon 1797420000000", 1], ["daemon 2026-12-17T10:00:00.000Z", 1],
                ["down before 1797420000000", 1], ["far 1797420000000", 1],
                ["keys 1797420000000", 1], ["lock 1797420000000", 1],
                ["plain 1797420000000", 1], ["stood before 1797420000000", 1],
                ["worded 1797420000000", 1], ["worded 2026-12-17T10:00:00.000Z", 1],
                ["answers let go are weighed", 1]])
                && JSON.stringify(counts) === JSON.stringify([2, 7, 1, 0, 9, 1, 1, 1]),
            JSON.stringify([rows, counts]));
    }

    // An ask the daemon keeps through its session's park is served
    // unheard and silent while that session is away, and its session,
    // woken, says it again under a new count, as any start does
    // (above). With the shell standing through it the ask went by the
    // bell before the park, so the wake's is one a start says again
    // and rings for nothing, through a start of the daemon between
    // too, when the record leaves and comes back as it was kept. A
    // shell begun while the session was parked heard the ask only as
    // kept: it had gone by no bell here, so the wake's read as raised
    // over one heard and rang, for an ask that stood before the shell
    // (a read for DM2UB0, 2026-12-16). One heard as kept goes by the
    // bell for nothing (Sessions.qml's onWantsChanged).
    function bellLeavesWhatAParkHeld(live, bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const now = new Date().toISOString();
        const asked = 1797417048910;
        const woken = 1797425627088;
        const ask = (pile, raised, rings) => ({
            known: `LIVE01 approval@${pile} raised:${raised}`, wants: "approval",
            since: pile === "before" ? "2000-01-04T00:00:00.000Z" : now,
            rings: rings, putOff: false, said: `Allow ${pile}?`,
            sum: pile === "before" ? "fedcba9876543210" : "89abcdef01234567",
            answers: { want: `approval@${pile}`, own: false, raised: raised, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } });
        // What the daemon serves of LIVE01: its record as it stood, with
        // `also` beside it, and as one kept through a park where `kept`.
        const told = (also, kept) => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [Object.assign({}, first, also === null ? {} : { also: also },
                kept ? { unheard: true, parked: true, rings: false } : {})] }));
        const before = bells();
        const heard = [[[ask("parked", asked, true)], false],
            [[ask("parked", asked, false)], true], [null, false],
            [[ask("parked", asked, false)], true], [[ask("parked", woken, true)], false],
            [null, false], [[ask("before", asked, false)], true],
            [[ask("before", woken, true)], false]].map(([also, kept]) => {
            told(also, kept);
            return bells() - before;
        });
        told(null, false);
        Sessions.rung = rungWas;
        expect("the bell rings once for an ask, and for nothing as its session parks, as the "
            + "daemon starts and serves it kept again and as its session, woken, says it "
            + "under a new count; and for nothing as a session wakes whose ask a shell "
            + "begun while it was parked heard only as kept",
            JSON.stringify(heard) === "[1,1,1,1,1,1,1,1]", JSON.stringify(heard));
    }

    // For You holds back the to-do a session on another machine raised as
    // it ended unfinished while that session asks him itself, and lets it
    // rise with no notice of its own only where that ask had its bell
    // here (VV0WMB and DM2UB0, 2026-12-17: "where the session's ask rang
    // for it, that was the bell"; "a want served is not a want that
    // rang"). An ask that stood before the shell began rang for nothing
    // and left nothing that says it ever rang; one that came since went
    // by the bell, rung or shown before him; and one he put off he has
    // had, whenever it came, by the daemon's word of it or by his
    // press here, which is held as asked of the daemon already so
    // that the shell asks it nothing (the forgetting stage counts
    // what the daemon was asked).
    function aWantIsNoticedWhereItHadItsBell() {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const leftWas = Sessions.wantsLeft;
        const againWas = Sessions.wantsAgain;
        const ask = (pile, since) => ({
            known: `LIVE01 approval@${pile} raised:7`, wants: "approval", since: since,
            rings: true, putOff: false, said: `Allow ${pile}?`, also: [],
            answers: { want: `approval@${pile}`, own: false, raised: 7, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } });
        const told = leads => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [Object.assign({}, first, leads)] }));
        const noticed = address => String(Sessions.wantsNoticed ?? "").split(" ")
            .includes(address);
        const stood = ask("stood", "2000-01-06T00:00:00.000Z");
        told(stood);
        const heard = [noticed("LIVE01")];
        told(Object.assign({}, stood, { putOff: true, rings: false }));
        heard.push(noticed("LIVE01"));
        told(stood);
        heard.push(noticed("LIVE01"));
        Sessions.wantsAgain = Object.assign({}, againWas, { [stood.known]: "LIVE01" });
        Sessions.wantsLeave({ LIVE01: stood.known });
        heard.push(noticed("LIVE01"));
        Sessions.wantsLeave({});
        told(ask("since", new Date().toISOString()));
        heard.push(noticed("LIVE01"), noticed("NOSUCH"));
        told({});
        Sessions.rung = rungWas;
        Sessions.wantsLeave(leftWas);
        Sessions.wantsAgain = againWas;
        expect("a session's ask is noticed where it went by the bell since the shell began, "
            + "where the daemon says he put it off or he put it off here, and not where it "
            + "stood before the shell or no session asks",
            JSON.stringify(heard) === "[false,true,false,true,true,false]",
            JSON.stringify(heard));
    }

    // What the bell keeps of asks is bounded: the names and raisings it
    // told and said a put-off line for, and the raisings heard of each
    // want, were kept for the shell's life, a key more for every turn's
    // end of every session and the whole of them copied at each (two
    // councils, 2026-12-12). Of what no record asks now the newest are
    // kept and the oldest let go (WantRaisings.js's wantsKept), since a
    // presence replaced by rename leaves its folder for a moment and an
    // ask let go with its record would ring again as it came back. What
    // a record asks now is kept whatever its age: an ask standing, told
    // before three hundred that came and went, rings no second time and
    // is from beneath what it was. The count of the put-off lines said
    // for an ask still put off stands too, though no record names it:
    // let go, the line began again. So does each count of a session
    // with two asks put off, kept as a list, and each goes with the
    // rest once its ask is put off no more. And an ask is told by its raising
    // having gone by the bell where its names were let go: one raised
    // over it that rings for nothing here takes the record, the names
    // age past three hundred more, and come up again it rang a second
    // time (a council, 2026-12-12). Put off after it rang, it says no
    // put-off line as it comes up so either: that line asked the names
    // alone, and said of an ask that had rung that no bell rang for it
    // (a later council that day; sessions-heard.sh counts the lines).
    function bellLetsGoOfTheGone(bells) {
        const first = Sessions.wants.LIVE01;
        const rungWas = Sessions.rung;
        const leftWas = Sessions.wantsLeft;
        const stands = { known: "LIVE01 approval@held asks:held", wants: "approval",
            since: new Date().toISOString(), rings: true, putOff: false, said: "Allow held?",
            answers: { want: "approval@held", raised: 3, own: false, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } };
        const beside = Object.assign({}, stands, { known: "LIVE01 look-held", wants: "look",
            rings: false, answers: null });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const gone = (of, as) => Array.from({ length: 300 }, (_, at) => at).reduce((all, at) =>
            Object.assign(all, { [`${as ?? "GONE"}${at} approval@then${
                of === true ? ` raised:${at}` : ""}`]: of }), {});
        told([stands]);
        const before = bells();
        Sessions.wantsLeft = Object.assign({}, leftWas, { PUTOFF: [
            { known: "PUTOFF q-0", kind: "question", at: Date.now() },
            { known: "PUTOFF look-0", kind: "look", at: Date.now() }] });
        const counts = () => ["\nPUTOFF q-0", "\nPUTOFF look-0"]
            .map(name => Sessions.unrung[name]);
        Sessions.told = Object.assign({}, Sessions.told, gone(true));
        Sessions.unrung = Object.assign({ "\nPUTOFF q-0": 8, "\nPUTOFF look-0": 2 },
            Sessions.unrung, gone(true));
        Sessions.raisings = Object.assign({}, Sessions.raisings,
            gone({ first: 1, newest: 1 }));
        told([stands, beside]);
        const left = kept => Object.keys(kept).filter(name => name.startsWith("GONE"));
        const got = [bells() - before,
            [Sessions.told, Sessions.unrung, Sessions.raisings].map(kept =>
                [left(kept).length, left(kept)[0].split(" ")[0]]),
            Sessions.told[stands.known], Sessions.told["LIVE01 approval@held raised:3"],
            Sessions.raisings["LIVE01 approval@held"], counts()];
        told([stands]);
        const after = bells() - before;
        const over = Object.assign({}, stands, { known: "LIVE01 approval@held asks:over",
            rings: false, answers: Object.assign({}, stands.answers, { raised: 5 }) });
        told([over]);
        Sessions.told = Object.assign({}, Sessions.told, gone(true, "LATER"));
        told([over, beside]);
        const flushed = [stands.known, "LIVE01 approval@held raised:3"]
            .map(name => name in Sessions.told);
        told([stands]);
        const again = bells() - before;
        // The daemon is held as asked of it already: what the shell
        // asks by itself is weighed elsewhere (putOffStandsForFew). Put
        // off as his key keeps it, with the marks of what it said and
        // offered, so the one raised over it, which says and offers the
        // same, is held to be it and the put-off stands beneath it.
        Sessions.wantsLeft = Object.assign({}, leftWas,
            WantsLeft.left({}, "LIVE01", stands, Date.now()));
        told([over]);
        Sessions.told = Object.assign({}, Sessions.told, gone(true, "AFTER"));
        Sessions.unrung = Object.assign({}, Sessions.unrung, gone(true, "AFTER"));
        told([over, beside]);
        const putOff = [stands.known, "LIVE01 approval@held raised:3"]
            .map(name => name in Sessions.told || name in Sessions.unrung);
        Sessions.wantsAgain = Object.assign({}, Sessions.wantsAgain,
            { [stands.known]: "LIVE01" });
        told([stands]);
        const hushedAs = Object.keys(Sessions.hushed);
        const countsThen = counts();
        Sessions.wantsLeft = leftWas;
        told(null);
        Sessions.rung = rungWas;
        const cleared = kept => Object.keys(kept)
            .filter(name => !/^(GONE|LATER|AFTER|\nPUTOFF)/u.test(name))
            .reduce((all, name) => Object.assign(all, { [name]: kept[name] }), {});
        Sessions.told = cleared(Sessions.told);
        Sessions.unrung = cleared(Sessions.unrung);
        Sessions.raisings = cleared(Sessions.raisings);
        expect("of what the bell keeps of asks no record asks now the newest stay and the "
            + "oldest go, and an ask standing, told before them all, is kept and rings no "
            + "second time, told again after; the counts of two asks of one session "
            + "still put off stand, and go once they are put off no more; "
            + "and an ask whose names were let go beneath another rings no second time "
            + "as it comes up, and put off then is hushed as itself with its names let "
            + "go again",
            Number.isFinite(got[4]?.belledAt)
                && JSON.stringify(got.concat([after, flushed, again, putOff, hushedAs, countsThen]))
                === JSON.stringify([0,
                    [[256, "GONE44"], [256, "GONE44"], [256, "GONE44"]], true, true,
                    { first: 3, newest: 3, belled: 3, belledAt: got[4].belledAt,
                        asked: 3, sounded: "rung" }, [8, 2], 0,
                    [false, false], 0,
                    [false, false], [stands.known], [null, null]]),
            JSON.stringify(got.concat([after, flushed, again, putOff, hushedAs, countsThen])));
    }

    // Marked here, his keys in use and his screen unlocked, a bell free to
    // ring is held while a call is on (Joel, 2026-12-15: "silence the bell
    // in calls for sure"). The calls program is asked once as the bell
    // comes due and nothing sounds until it ends: 0 holds the bell, and 1,
    // an end that couldn't tell and a program that couldn't be run each
    // ring it. One that never ends is ended at the second look of its
    // patience and rings, and its answer come after rings no second time.
    // A screen locked while the program is asked holds the bell as the
    // lock does. What is said of each is read from the journal
    // (sessions-heard.sh).
    function bellIsHeldOnACall(bells, heardAnew) {
        root.callAsks = [];
        const answered = ended => root.callAsks.splice(0).map(ask => {
            ask.then(ended);
            return ask.command;
        }).join(" | ");
        const rows = [
            ["a call is on", 0, 0],
            ["no call is on", 1, 1],
            ["the calls program couldn't tell", 69, 1],
            ["the calls program couldn't be run", null, 1]
        ];
        const got = rows.map(([, ended]) => {
            const before = bells();
            const unanswered = heardAnew() - before;
            return [unanswered, answered(ended), bells() - before];
        });
        rows.forEach(([what, , wanted], at) => expect(`the want bell, where ${what}`,
            JSON.stringify(got[at]) === JSON.stringify([0, "on-a-call", wanted]),
            `${JSON.stringify(got[at])}, wanted ${wanted} more once on-a-call ended`));
        const before = bells();
        heardAnew();
        Sessions.callTimer.triggered();
        const oneLook = [bells() - before, Sessions.callAsking.length];
        Sessions.callTimer.triggered();
        const twoLooks = [bells() - before, Sessions.callAsking.length,
            Sessions.callTimer.running];
        answered(0);
        expect("a calls program that never ends is ended at its second look, and the bell "
            + "rings once, its answer come after ringing no more",
            JSON.stringify([oneLook, twoLooks, bells() - before])
                === "[[0,1],[1,0,false],1]",
            JSON.stringify([oneLook, twoLooks, bells() - before]));
        const unlocked = bells();
        heardAnew();
        Sessions.behindTheLock = true;
        answered(1);
        Sessions.behindTheLock = false;
        Sessions.lockLetGo = true;
        expect("a screen locked while the calls program is asked holds the bell",
            bells() === unlocked, `${bells() - unlocked} rung`);
        root.callAsks = null;
    }

    function bellAsksTheFocus(live, bells, heardAnew) {
        const kept = { listed: Niri.windows, current: Niri.current, pid: Sessions.kittyPidRead };
        const p = Quickshell.env("PORTAL_PID");
        // A browser's window among them, as the one that had his keys on
        // 2026-12-18 while a bell rang rightly, and a portal the launcher
        // opened: what is said under each is read from the journal.
        const far = Sessions.portalNamed("FARAWY");
        Niri.windows = Object.assign({}, kept.listed,
            { "90": { id: 90, pid: 900, title: "zsh", opened: "kitty" },
                "8": { id: 8, pid: 213705, title: "Inbox", opened: "google-chrome" },
                "77": { id: 77, pid: 4242, title: "Far", opened: far } });
        Sessions.kittyPidRead = "4242";
        const rows = [
            ["its own window has the keys", live.window.id, "", 0],
            ["a portal with the keys shows its cell", 90, `LIVE01 ${p}\n`, 0],
            ["that portal shows another cell", 90, `OUTRCH ${p}\n`, 1],
            ["the line naming its cell is no running portal's", 90, "LIVE01 1\n", 1],
            ["a terminal with the keys holds no portal", 90, "", 1],
            ["a browser has the keys, where no portal is typed", 8, "", 1],
            ["a portal the launcher opened shows another cell", 77, "", 1, `OUTRCH ${p}\n`],
            ["no window has the keys", null, `LIVE01 ${p}\n`, 1]
        ];
        const got = rows.map(([, current, says, , onFar]) => {
            Niri.current = current;
            shownInKitty.setText(says);
            shownOnFar.setText(onFar ?? "");
            const before = bells();
            return heardAnew() - before;
        });
        rows.forEach(([what, , , wanted], at) => expect(`the want bell, where ${what}`,
            got[at] === wanted, `${got[at]} more, wanted ${wanted}`));
        Niri.windows = kept.listed;
        Niri.current = kept.current;
        Sessions.kittyPidRead = kept.pid;
        shownInKitty.setText("");
    }

    // While a layer of the shell's holds his keys, the launcher's card,
    // the talk line, a question of polkit's or the askpass's, or the
    // region picker, no window shows a session to him: he is in the
    // layer, not reading the cell beneath it. niri goes on naming the
    // window beneath as the one his keys were in, so a session with a
    // window of its own was spared the bell there, while a portal's
    // cell rang, its file taken away as kitty lost the keys: one sight,
    // two answers (his laptop, 2026-12-18, the launcher open; DM2UB0's
    // ruling that day; Joel, 2026-12-10: "cloud machines and non cloud
    // machines need to be treated the same"). Each row takes its layers
    // as the surfaces tell them (Sessions' layerTook), lets some go,
    // puts his keys' window and the portal's file as it says, and hears
    // the record's ask as new: with any layer up it rings, whichever
    // window is beneath and whatever a portal's file still says, and
    // with none up, or one come and gone, it is spared as ever. What is
    // said under each bell is read from the journal (sessions-heard.sh).
    //
    // Two things stay as they were under a layer: an ask come up from
    // beneath one that went by the bell rings for nothing, and so does
    // the same ask reaching again, its record gone and back.
    //
    // And a look lets a notice go only for what is in front of him: the
    // notice of a bell rung for the window beneath a layer stands while
    // the layer does, though that window comes to be the one niri names
    // under it, and is let go as the last layer gives the keys back onto
    // that window; given back onto another, it stands.
    function bellAsksTheLayer(live, bells, heardAnew) {
        const kept = { listed: Niri.windows, current: Niri.current, pid: Sessions.kittyPidRead,
            rung: Sessions.rung };
        const p = Quickshell.env("PORTAL_PID");
        const own = live.window.id;
        Niri.windows = Object.assign({}, kept.listed,
            { "90": { id: 90, pid: 900, title: "zsh", opened: "kitty" } });
        Sessions.kittyPidRead = "4242";
        const cell = `LIVE01 ${p}\n`;
        const rows = [
            ["no layer is up over its own window", [], [], own, "", 0],
            ["the launcher is up over its own window", ["the launcher"], [], own, "", 1],
            ["the launcher is up over a portal whose file still says its cell",
                ["the launcher"], [], 90, cell, 1],
            ["the launcher is up over a portal that took its file away",
                ["the launcher"], [], 90, "", 1],
            ["the talk line is up over its own window", ["the talk line"], [], own, "", 1],
            ["a question of polkit's is up over its own window", ["polkit's question"], [],
                own, "", 1],
            ["a question of the askpass's is up over its own window",
                ["the askpass's question"], [], own, "", 1],
            ["the region picker is up over its own window", ["the region picker"], [], own, "",
                1],
            ["the launcher came and went over its own window", ["the launcher"],
                ["the launcher"], own, "", 0],
            ["the talk line stands, the launcher taken over it gone again",
                ["the talk line", "the launcher"], ["the launcher"], own, "", 1],
            ["the launcher stands over the talk line, taken first",
                ["the talk line", "the launcher"], [], own, "", 1],
            ["the launcher is up over no window", ["the launcher"], [], null, "", 1],
            ["no layer is up over a portal showing its cell", [], [], 90, cell, 0]
        ];
        const got = rows.map(([, took, left, current, says]) => {
            took.forEach(whose => Sessions.layerTook(whose));
            left.forEach(whose => Sessions.layerLeft(whose));
            Niri.current = current;
            shownInKitty.setText(says);
            const before = bells();
            const rang = heardAnew() - before;
            took.forEach(whose => Sessions.layerLeft(whose));
            return rang;
        });
        const wanted = rows.map(row => row[5]);
        expect("the want bell rings while a layer of the shell's holds his keys, whatever "
            + "window is beneath, and is spared as ever with none up: "
            + rows.map(row => row[0]).join("; "),
            JSON.stringify(got) === JSON.stringify(wanted),
            `${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`);
        shownInKitty.setText("");
        // An ask of its own want, raised under the launcher over its own
        // window; one from beneath it; and the first reaching again.
        const first = Sessions.wants.LIVE01;
        const now = new Date().toISOString();
        const ask = (mark, raised) => ({
            known: `LIVE01 approval@layered raised:${raised}`, wants: "approval", since: now,
            rings: true, putOff: false, said: `Allow ${mark}?`,
            answers: { want: "approval@layered", own: false, raised: raised, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } });
        const told = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        Niri.current = own;
        Sessions.layerTook("the launcher");
        const before = bells();
        const under = [() => told([ask("upper", 60)]), () => told([ask("lower", 55)]),
            () => told([ask("upper", 60)]),
            () => {
                told(null);
                told([ask("upper", 60)]);
            }].map(step => {
            step();
            return bells() - before;
        });
        expect("under a layer a new ask of a session whose own window is beneath rings, and "
            + "for nothing as one comes up from beneath it, as it is told again or as its "
            + "record leaves and is back",
            JSON.stringify(under) === "[1,1,1,1]", JSON.stringify(under));
        // Its notice, through the layer and as the layer leaves.
        const noticed = [Sessions.ringing === live];
        Niri.current = 90;
        Niri.current = own;
        noticed.push(Sessions.ringing === live);
        Sessions.layerTook("the talk line");
        Sessions.layerLeft("the launcher");
        noticed.push(Sessions.ringing === live);
        Sessions.layerLeft("the talk line");
        noticed.push(Sessions.ringing === live);
        // And one raised after it, rung under a layer that then gives
        // the keys back onto another window.
        Sessions.layerTook("the launcher");
        told(null);
        told([ask("elsewhere", 70)]);
        Niri.current = 90;
        Sessions.layerLeft("the launcher");
        noticed.push(Sessions.ringing === live);
        Niri.current = own;
        noticed.push(Sessions.ringing === live);
        expect("the notice of a bell rung for the window beneath a layer stands while a "
            + "layer does, that window coming under it and one layer leaving another up, "
            + "and is let go as the last gives the keys back onto it; given back onto "
            + "another window it stands, until he is in its own",
            JSON.stringify(noticed) === "[true,true,true,false,true,false]",
            JSON.stringify(noticed));
        told(null);
        Niri.windows = kept.listed;
        Niri.current = kept.current;
        Sessions.kittyPidRead = kept.pid;
        Sessions.rung = kept.rung;
    }

    // Behind the lock no window shows a session to him either, for a
    // session with a window of its own and a portal's cell alike
    // (DM2UB0's ruling, 2026-12-18): an ask that comes then goes by the
    // bell's road whole, its sound held and spent, and what it is kept
    // by is what the notice is of, which stands at his return. Asked of
    // the window beneath, which niri goes on naming, such an ask of a
    // session whose own window that was went by as shown and left no
    // notice, where a cell's left one. Each row forgets what the bell
    // last rang for, locks or doesn't, puts his keys' window and the
    // portal's file as it says and hears the record's ask as new, then
    // unlocks and weighs what rings again: how many bells sounded
    // through it all, and whether the notice stands after. Unlocked,
    // with no layer up, both are spared as ever and no notice comes.
    // sessions-heard.sh counts the line said under each one's sound.
    function bellAsksTheLock(live, bells, heardAnew) {
        const kept = { listed: Niri.windows, current: Niri.current, pid: Sessions.kittyPidRead,
            rung: Sessions.rung };
        const p = Quickshell.env("PORTAL_PID");
        const own = live.window.id;
        Niri.windows = Object.assign({}, kept.listed,
            { "90": { id: 90, pid: 900, title: "zsh", opened: "kitty" } });
        Sessions.kittyPidRead = "4242";
        const cell = `LIVE01 ${p}\n`;
        const rows = [
            ["locked over its own window", true, own, "", [0, true]],
            ["locked over a portal whose file still says its cell", true, 90, cell, [0, true]],
            ["locked over a portal that took its file away", true, 90, "", [0, true]],
            ["locked over no window", true, null, "", [0, true]],
            ["unlocked, its own window with the keys", false, own, "", [0, false]],
            ["unlocked, a portal with the keys showing its cell", false, 90, cell, [0, false]]
        ];
        const got = rows.map(([, locked, current, says]) => {
            Sessions.rung = "";
            Niri.current = current;
            shownInKitty.setText(says);
            const before = bells();
            Sessions.behindTheLock = locked;
            heardAnew();
            Sessions.behindTheLock = false;
            Sessions.lockLetGo = true;
            Sessions.stoppedChanged();
            return [bells() - before, Sessions.ringing === live];
        });
        const wanted = rows.map(row => row[4]);
        expect("an ask that comes behind the lock sounds nothing, then or at his return, and "
            + "its notice stands after, whatever window is beneath; unlocked, one shown by "
            + "the window with his keys leaves none: " + rows.map(row => row[0]).join("; "),
            JSON.stringify(got) === JSON.stringify(wanted),
            `${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`);
        shownInKitty.setText("");
        Niri.windows = kept.listed;
        Niri.current = kept.current;
        Sessions.kittyPidRead = kept.pid;
        Sessions.rung = kept.rung;
    }

    // An answer of his come back, turned back by its session or let go
    // by the agents daemon, and the notice of an ask whose record left
    // and is back, each ask whether the window with his keys shows the
    // session, and each is answered no while a layer of the shell's
    // holds them: the bell rings for the answer turned back and for the
    // one let go, and the notice come back stands, his keys' window its
    // own beneath the launcher throughout. With no layer each is spared
    // there, as the cases above each hold.
    function bellAsksTheLayerOfAnAnswerBack(live, bells) {
        const first = Sessions.wants.LIVE01;
        const kept = { rung: Sessions.rung, current: Niri.current, counts: Sessions.turnCounts };
        const now = new Date().toISOString();
        const raised = 1797417048910;
        const asks = (pile, gone) => Object.assign({ wants: "approval", since: now, rings: true,
            putOff: false, said: `Layer ${pile}?`,
            sum: `bbbbbbbbbbbbbbb${["turned", "let", "back"].indexOf(pile)}`,
            known: `LIVE01 approval@layer-${pile} raised:${raised}`,
            answers: { want: `approval@layer-${pile}`, raised: raised, own: false, choices: [
                { value: "yes", label: "Yes", description: "", recommended: false }] } },
            gone ?? {});
        const beside = also => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [also === null ? first : Object.assign({}, first, { also: also })] }));
        const leading = record => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [record] }));
        const before = bells();
        Niri.current = live.window.id;
        Sessions.layerTook("the launcher");
        const stood = [
            // Turned back before its ask stands, the launcher's foot not saying it.
            () => {
                Sessions.answerTurned("live01", "approval@layer-turned",
                    { why: "", open: false, at: new Date(raised + 1000).toISOString() });
                beside([asks("turned")]);
            },
            // Rung for, answered from the launcher, and served again let go.
            () => {
                beside(null);
                leading(Object.assign({}, first, asks("let")));
                Sessions.visit("live01");
                leading(first);
                leading(Object.assign({}, first, asks("let", { answeredAt: 1797420000000,
                    answerRefused: "your yes grew old", answerRefusedBy: "aged" })));
            },
            // Rung for, its record leaving and coming back.
            () => {
                leading(first);
                beside([asks("back")]);
                beside(null);
                beside([asks("back")]);
            }].map(step => {
            step();
            return [bells() - before, Sessions.ringing === live];
        });
        Sessions.layerLeft("the launcher");
        beside(null);
        Sessions.turnsKeep({});
        Sessions.turnsPaired = {};
        Sessions.turnCounts = kept.counts;
        Niri.current = kept.current;
        Sessions.rung = kept.rung;
        expect("under a layer, his keys' window its own beneath, the bell rings for an "
            + "answer of his its session turned back and for one the agents daemon let go, "
            + "the second after the bell its ask had by itself, and the notice of an ask "
            + "whose record left and is back stands",
            JSON.stringify(stood) === "[[1,true],[3,true],[4,true]]", JSON.stringify(stood));
    }

    // An answer he didn't wait for, a reply the harness files as a want and
    // marks, makes its own softer sound in the bell's place (Joel,
    // 2026-12-11: "softer sound makes sense, and a slightly different
    // one"): the bell stays silent for it, the sound is held as the bell is
    // while his desktop marks him away or his keys have been an hour still
    // ("still", for that row), and a want whose mark is anything
    // but true, or that says none, rings as an ask does, as does one whose
    // presence speaks of another moment than the want the daemon rang for;
    // and while notices are held neither sounds. Each row is the bells
    // and the softer sounds one hearing adds; `marked` says the mark and
    // tells the ask as new, and "quiet" holds notices for that row.
    function answerSoundsSofter(live, bells, marked) {
        const softer = () => Niri.spawns
            .filter(one => one === "ring --volume=0.5 answer.oga").length;
        const reply = { kind: "question", since: Sessions.rang(live).since,
            said: "Answered you: it's on main", answer: true };
        const rows = [
            ["for an answer he didn't wait for", reply, "here", [0, 1]],
            ["for an answer while he's marked away", reply, "away", [0, 0]],
            ["for an answer while his keys are an hour still", reply, "still", [0, 0]],
            ["for an ask that says no mark", { kind: "question", since: reply.since }, "here",
                [1, 0]],
            ["for a want whose mark isn't true", Object.assign({}, reply, { answer: "true" }),
                "here", [1, 0]],
            ["for an ask for his yes that says the mark",
                Object.assign({}, reply, { kind: "approval" }), "here", [1, 0]],
            ["for an ask for his yes that says the mark, while he's marked away",
                Object.assign({}, reply, { kind: "approval" }), "away", [0, 0]],
            ["for an answer of another moment than the want that rang",
                Object.assign({}, reply, { since: "2026-12-11T00:00:00.000Z" }), "here", [1, 0]],
            ["for an answer while notices are held", reply, "quiet", [0, 0]]
        ];
        const got = rows.map(([, wants, mark]) => {
            live.presence.wants = wants;
            const before = [bells(), softer()];
            Quiet.on = mark === "quiet";
            root.keysStill = mark === "still";
            marked(mark === "away" ? "away" : "here", "changed");
            Quiet.on = false;
            root.keysStill = false;
            return [bells() - before[0], softer() - before[1]];
        });
        live.presence.wants = undefined;
        rows.forEach(([what, , , wanted], at) => expect(`the bell and the softer sound, ${what}`,
            JSON.stringify(got[at]) === JSON.stringify(wanted),
            `${JSON.stringify(got[at])} more, wanted ${JSON.stringify(wanted)}`));
    }

    // Whether the window with the keys shows a session (Sessions' focusCell
    // and focusShows), read as `far`, `out` and `live` in turn, a 1 for each
    // it shows: a session's own window as ever, and a portal's by the cell
    // its file says it shows now, since he moves from cell to cell inside
    // one. The portal's file is named by the address the launcher opened it
    // on, or by the pid of the kitty he typed `portal` in, and its line is
    // believed only whole, and only while the pid it names is a portal's:
    // the check runs a program named so (stand-ins/portal-running.sh) and
    // says its pid, this run's own first process stands for a program that
    // runs and is no portal, as does one the check runs under a longer name
    // that begins and ends with the portal's, and a pid no machine counts to
    // for one gone. Each row says every file it reads, the rest emptied, and
    // what the sessions kitty's pid file says, so none leans on the row
    // before but for what the journal was already told of a file, which
    // sessions-heard.sh counts.
    function portalsShown(far, out, live) {
        const kept = { listed: Niri.windows, current: Niri.current, pid: Sessions.kittyPidRead,
            windows: Sessions.windowsKept, filed: Sessions.kittyPidNow() };
        const named = Sessions.portalNamed("FARAWY");
        const p = Quickshell.env("PORTAL_PID");
        const like = Quickshell.env("PORTAL_LIKE_PID");
        // Asked before any row, so a stand-in that died, or isn't named yet, is said as
        // that and not as a row's reader gone wrong.
        expect("the check's own portal runs under the portal's name, and its like under another",
            Sessions.readNow(`/proc/${p}/comm`) === "portal\n"
                && Sessions.readNow(`/proc/${like}/comm`) === "portal-portal\n",
            `${Sessions.readNow(`/proc/${p}/comm`)} ${Sessions.readNow(`/proc/${like}/comm`)}`);
        Niri.windows = Object.assign({}, kept.listed, {
            "77": { id: 77, pid: 4242, title: "Far", opened: named },
            "78": { id: 78, pid: 880, title: "Far", opened: named },
            "79": { id: 79, pid: 4242, title: "Far", opened: Sessions.portalNamed("../escape") },
            "90": { id: 90, pid: 900, title: "zsh", opened: "kitty" },
            "91": { id: 91, pid: 4242, title: "zsh", opened: "kitty" },
            "93": { id: 93, pid: 4242, title: "\u03c0", opened: "pi-session.4" },
            "94": { id: 94, pid: null, title: "zsh", opened: "kitty" },
            "95": { id: 95, pid: 901, title: "zsh", opened: "kitty" },
            "96": { id: 96, pid: null, title: "Far", opened: named }
        });
        const files = { far: shownOnFar, kitty: shownInKitty, ours: shownInOurs,
            unnamed: shownUnnamed, outside: shownOutside };
        const shows = () => {
            const cell = Sessions.focusCell();
            return [far, out, live].map(one => Sessions.focusShows(one, cell) ? 1 : 0).join("");
        };
        // Each row: what it holds, the sessions kitty's pid as read, the
        // window with the keys, what each file says, who is shown, and
        // what that pid's file says where it isn't the pid read.
        const rows = [
            ["no window has the keys, whatever a file named for no pid says", "4242", null,
                { unnamed: `FARAWY ${p}\n` }, "000"],
            ["nor does a window whose pid niri doesn't say read that file", "4242", 94,
                { unnamed: `FARAWY ${p}\n` }, "000"],
            ["a session's own window shows it", "4242", live.window.id, {}, "001"],
            ["a portal that wrote none shows none", "4242", 77, {}, "000"],
            ["one the launcher opened shows the cell its file says", "4242", 77,
                { far: `FARAWY ${p}\n` }, "100"],
            ["one moved inside shows the cell it moved to", "4242", 77,
                { far: `OUTRCH ${p}\n` }, "010"],
            ["whatever the case its line spells it in", "4242", 77,
                { far: `outrch ${p}\n` }, "010"],
            ["a line whose portal runs no longer shows none", "4242", 77,
                { far: "OUTRCH 4194304\n" }, "000"],
            ["nor one whose pid runs and is no portal's", "4242", 77,
                { far: "OUTRCH 1\n" }, "000"],
            ["one believed again shows its cell", "4242", 77, { far: `FARAWY ${p}\n` }, "100"],
            ["nor one whose program's name only holds the portal's", "4242", 77,
                { far: `OUTRCH ${like}\n` }, "000"],
            ["nor a pid of more figures than the kernel counts to", "4242", 77,
                { far: "OUTRCH 12345678\n" }, "000"],
            ["nor a line with no pid", "4242", 77, { far: "OUTRCH\n" }, "000"],
            ["nor two lines", "4242", 77, { far: `OUTRCH ${p}\nFARAWY ${p}\n` }, "000"],
            ["nor a cell and a pid on a line each", "4242", 77, { far: `OUTRCH\n${p}\n` }, "000"],
            ["nor a line that doesn't end", "4242", 77, { far: `OUTRCH ${p}` }, "000"],
            ["nor a pid that is a path to the portal's own", "4242", 77,
                { far: `OUTRCH ${p}/../${p}\n` }, "000"],
            ["nor a cell whose capitals alone make an address", "4242", 77,
                { far: `L\u0131VE01 ${p}\n` }, "000"],
            ["nor again a line with no pid, no line believed since the last", "4242", 77,
                { far: "OUTRCH\n" }, "000"],
            ["nor does a terminal of his own whose file's line has no pid, said by its own name",
                "4242", 90, { kitty: "OUTRCH\n" }, "000"],
            ["a window another program named as a portal's shows none", "4242", 78,
                { far: `FARAWY ${p}\n` }, "000"],
            ["nor is the launcher's own while the sessions kitty's pid isn't known", "", 77,
                { far: `FARAWY ${p}\n` }, "000"],
            ["nor another program's named as one, that pid unknown", "", 78,
                { far: `FARAWY ${p}\n` }, "000"],
            ["nor one named as one whose pid niri doesn't say, that pid unknown", "", 96,
                { far: `FARAWY ${p}\n` }, "000"],
            ["the launcher's own is, once that pid's file says it, read for the ask", "", 77,
                { far: `FARAWY ${p}\n` }, "100", "4242"],
            ["a portal's name whose letters make no address reads no file", "4242", 79,
                { outside: `FARAWY ${p}\n` }, "000"],
            ["a terminal of his own with no portal's file shows none", "4242", 90, {}, "000"],
            ["nor by a line with no pid again, said once more, its file read empty between",
                "4242", 90, { kitty: "OUTRCH\n" }, "000"],
            ["nor one whose file isn't there, no row having written it", "4242", 95, {}, "000"],
            ["one he typed portal in shows its cell, by its kitty's pid", "4242", 90,
                { kitty: `FARAWY ${p}\n` }, "100"],
            ["and the next he moved to", "4242", 90, { kitty: `OUTRCH ${p}\n` }, "010"],
            ["the sessions' kitty's pid names no file, its windows sharing it", "4242", 91,
                { ours: `FARAWY ${p}\n` }, "000"],
            ["that pid unknown, a plain window is read by its pid", "", 91,
                { ours: `FARAWY ${p}\n` }, "100"],
            ["nor the sessions' kitty's own plain window, once that pid's file says it", "", 91,
                { ours: `FARAWY ${p}\n` }, "000", "4242"],
            ["but never one opened under a session's class", "", 93,
                { ours: `FARAWY ${p}\n` }, "000"]
        ];
        const taken = [];
        const got = rows.map(([, pid, current, says, , filed]) => {
            kittyPidFile.setText(`${filed ?? pid}\n`);
            Sessions.kittyPidRead = pid;
            Niri.current = current;
            for (const [which, file] of Object.entries(files))
                file.setText(says[which] ?? "");
            const shown = shows();
            if (Sessions.kittyPidRead !== pid)
                taken.push(current);
            return shown;
        });
        rows.forEach(([what, , , , wanted], at) => expect(`the window with the keys: ${what}`,
            got[at] === wanted, `${got[at]}, wanted ${wanted}`));
        expect("an ask takes no pid as the one windows are judged by, whatever its file says",
            taken.length === 0, JSON.stringify(taken));
        // One file rewritten wrongly and rightly in turn, nine times over: the
        // journal is given eight lines of it, which sessions-heard.sh counts.
        kittyPidFile.setText("\n");
        Sessions.kittyPidRead = "";
        Niri.current = 91;
        for (let turn = 0; turn < 9; turn += 1) {
            shownInOurs.setText("OUTRCH\n");
            Sessions.focusCell();
            shownInOurs.setText(`FARAWY ${p}\n`);
            Sessions.focusCell();
        }
        expect("the window with the keys shows no session that has no address",
            Sessions.focusShows({ address: "" }, "") === false, "shown");
        Sessions.kittyPidRead = "4242";
        const unsaid = [Sessions.portalFile(undefined, "4242"),
            Sessions.portalFile({ pid: null, opened: "kitty" }, "4242")];
        expect("no file is named for no window, or for one whose pid niri doesn't say",
            unsaid.join("") === "", JSON.stringify(unsaid));
        portalsSaid();
        // A window niri's own list lacks is read from the windows daemon's
        // records, as a session's window is.
        Niri.windows = kept.listed;
        Niri.current = 90;
        Sessions.kittyPidRead = "4242";
        shownInKitty.setText(`OUTRCH ${p}\n`);
        const unlisted = shows();
        Sessions.windowsKept = Object.assign(Object.create(null), kept.windows,
            { "window:90": { id: 90, pid: 900, opened: "kitty" } });
        expect("the window with the keys is read from the daemon's records where niri lists none",
            unlisted === "000" && shows() === "010", `${unlisted} ${shows()}`);
        expect("asked with no cell read for the pass, it reads the cell itself",
            Sessions.focusShows(out) && !Sessions.focusShows(far),
            `${Sessions.focusShows(out)} ${Sessions.focusShows(far)}`);
        Sessions.windowsKept = kept.windows;
        Niri.current = kept.current;
        kittyPidFile.setText(`${kept.filed}\n`);
        Sessions.kittyPidRead = kept.pid;
        for (const file of Object.values(files))
            file.setText("");
    }

    // What the journal is told of a portal's file (SessionWindows'
    // disbelieved, told and believed), which no row above can count: the
    // kernel's name for a program is its program's to choose, an escape
    // or a line end in it included, so it is said less its own line end
    // and with each character that isn't plain as a question mark; and
    // each kind of reason is said once for a file until it is read
    // believed or empty, eight lines at most.
    function portalsSaid() {
        const why = (comm, portals) =>
            SessionWindows.disbelieved({ cell: "X", pid: "7" }, comm, portals).why;
        const whys = [why("a b\u001b[1m\nc\n", false), why("portal \n", false), why("\n", false)];
        expect("a program's name is said plainly, how it differs from the portal's shown",
            JSON.stringify(whys) === JSON.stringify([
                "isn't believed, pid 7 running a?b??1m?c, no portal",
                "isn't believed, pid 7 running portal?, no portal",
                "isn't believed, pid 7 running a program of no name, no portal"]),
            JSON.stringify(whys));
        const pids = ["X 4194304\n", "X 12345678\n"].map(line => SessionWindows.shown(line)?.pid);
        expect("a pid is seven figures at most", pids[0] === "4194304" && pids[1] === undefined,
            JSON.stringify(pids));
        const turns = ["line", "gone", "line", null, "line", "gone"].reduce((was, kind) => {
            if (kind === null)
                return { kept: SessionWindows.believed(was.kept), says: was.says };
            const next = SessionWindows.told(was.kept, kind);
            return { kept: next.kept, says: was.says.concat([next.says]) };
        }, { kept: undefined, says: [] });
        expect("two reasons taking turns are said once each, and again once a line is believed",
            JSON.stringify(turns.says) === '["","",null,"",""]', JSON.stringify(turns.says));
        const many = Array.from({ length: 10 }).reduce(was => {
            const next = SessionWindows.told(SessionWindows.believed(was.kept), "line");
            return { kept: next.kept, says: was.says.concat([next.says]) };
        }, { kept: { kinds: [], lines: 0 }, says: [] });
        expect("a file is given eight lines, the eighth saying it is the last",
            JSON.stringify(many.says) === JSON.stringify(["", "", "", "", "", "", "",
                "; no more is said of this file until the shell starts again", null, null]),
            JSON.stringify(many.says));
        // What a bell that rang says of the keys (keysSaid), for the shapes
        // no bell above rang under: a window no file is read for, by each
        // reason none is, one named a portal's apart from any other of a
        // session's; and one niri names that the shell holds no record of,
        // apart from no window at all. Each of these is kitty's by the
        // app id it opened under, kitty's own name or a session's class,
        // and is said by its number alone.
        const portal = Sessions.portalNamed("FARAWY");
        const unreadFor = (app, pid, kitty) => ({ focused: "91", window: 91, app, name: "",
            unread: SessionWindows.unread(Sessions.aPortalsName(app), app.startsWith("pi-"), pid,
                kitty ?? "700") });
        const typed = { focused: "90", window: 90, app: "kitty", name: "kitty-900" };
        const opened = { focused: "77", window: 77, app: portal, name: "FARAWY" };
        const reads = [{ said: false, cell: "", doubt: "" },
            { said: true, cell: "", doubt: "gone" }, { said: true, cell: "OUTRCH", doubt: "" }];
        const keys = [unreadFor(portal, "800"), unreadFor("pi-session.4", "700"),
            unreadFor("kitty", ""), unreadFor("kitty", "700"), unreadFor(portal, "800", ""),
            { focused: "92", window: null }, { focused: "", window: null }]
            .concat(reads.map(read => Object.assign({}, typed, read)),
                reads.map(read => Object.assign({}, opened, read)))
            .map(SessionWindows.keysSaid);
        const rang = "sessions: as it rang window 91 had the keys, no portal's file read for it, ";
        const his = "sessions: as it rang window 90 had the keys, its portal's file kitty-900 ";
        const ours = "sessions: as it rang window 77 had the keys, its portal's file FARAWY ";
        expect("a bell that rang says which window of kitty's had the keys and what its file gave",
            JSON.stringify(keys) === JSON.stringify([
                `${rang}named a portal's but drawn by another than the sessions' terminal`,
                `${rang}opened under a session's class`, `${rang}of no pid niri says`,
                `${rang}drawn by the sessions' terminal`,
                `${rang}named a portal's while the sessions' terminal's pid is unread`,
                "sessions: as it rang window 92 had the keys, one the shell holds no record of",
                "sessions: as it rang no window had the keys",
                `${his}saying nothing`, `${his}not believed, its pid running nothing`,
                `${his}showing OUTRCH`, `${ours}saying nothing`,
                `${ours}not believed, its pid running nothing`, `${ours}showing OUTRCH`]),
            JSON.stringify(keys));
        // A window that opened under any other app id is named by it and
        // said not kitty, and what is read for it is said as the file a
        // portal would write, never as its portal's: on 2026-12-18 his
        // browser, window 8 of pid 213705, had the keys as a bell rang
        // rightly, and its line, of its portal's file kitty-213705 saying
        // nothing, was read by three cells as a portal's file found empty.
        // A kitty he starts under a class of his own is such a window too,
        // its file read as ever, so one showing a cell is a portal typed
        // there. Where no file is read the cause is said as one. The app
        // id is its program's to choose, so it is said plainly, cut at 64
        // characters, and as none where it is empty.
        const browser = { focused: "8", window: 8, app: "google-chrome", name: "kitty-213705" };
        const classed = { focused: "12", window: 12, app: "scratch", name: "kitty-555" };
        const others = [Object.assign({}, browser, reads[0]),
            Object.assign({}, classed, reads[1]), Object.assign({}, classed, reads[2]),
            Object.assign(unreadFor("google-chrome", ""), { focused: "8", window: 8 }),
            Object.assign(unreadFor("google-chrome", "700"), { focused: "8", window: 8 }),
            Object.assign({}, browser, reads[0], { app: "a b\u001b[1m\nc" }),
            Object.assign({}, browser, reads[0], { app: "" }),
            Object.assign({}, browser, reads[0], { app: "x".repeat(65) })]
            .map(SessionWindows.keysSaid);
        const named = app => `sessions: as it rang window 8 (${app}) had the keys, not kitty by `
            + "its app id, the file a portal there would write, kitty-213705, saying nothing";
        const scratch = "sessions: as it rang window 12 (scratch) had the keys, not kitty by "
            + "its app id, the file a portal there would write, kitty-555, ";
        const none = "sessions: as it rang window 8 (google-chrome) had the keys, not kitty by "
            + "its app id, and no portal's file was read for it, since ";
        expect("a bell that rang names a window that isn't kitty's by its app, and no portal's",
            JSON.stringify(others) === JSON.stringify([named("google-chrome"),
                `${scratch}not believed, its pid running nothing`, `${scratch}showing OUTRCH`,
                `${none}niri says no pid of it`, `${none}the sessions' terminal draws it`,
                named("a?b??1m?c"), named("no app id"), named(`${"x".repeat(64)}...`)]),
            JSON.stringify(others));
        // Where a layer of the shell's held his keys as the shell asked,
        // or his screen was locked, no window had them for him: the line
        // says which did, the layer by the name it told the sessions and
        // the lock ahead of any layer, and the window beneath by niri's
        // number and its app id, kitty's too, said as any app id is; one
        // the shell holds no record of by its number alone, and none as
        // none. Nothing is said of a portal's file there. On 2026-12-18,
        // the launcher open, the line said window 184 had the keys.
        const over = [Object.assign({}, typed, reads[2], { layer: "the launcher" }),
            Object.assign({}, browser, reads[0], { layer: "the talk line" }),
            { focused: "92", window: null, layer: "polkit's question" },
            { focused: "", window: null, layer: "the region picker" },
            Object.assign({}, browser, reads[0], { app: "a b\u001b[1m\nc",
                layer: "the askpass's question" }),
            Object.assign({}, typed, reads[2], { layer: "the launcher", locked: true }),
            { focused: "92", window: null, locked: true, layer: "" },
            { focused: "", window: null, locked: true, layer: "" },
            Object.assign({}, typed, reads[2], { layer: "", locked: false })]
            .map(SessionWindows.keysSaid);
        const layered = "sessions: as it rang a layer of the shell's had the keys, ";
        const lock = "sessions: as it came the lock had his screen, over ";
        expect("a bell says the layer of the shell's that had his keys, or that the lock "
            + "had his screen, and the window beneath, in place of the window having them",
            JSON.stringify(over) === JSON.stringify([
                `${layered}the launcher, over window 90 (kitty)`,
                `${layered}the talk line, over window 8 (google-chrome)`,
                `${layered}polkit's question, over window 92, one the shell holds no record of`,
                `${layered}the region picker, over no window`,
                `${layered}the askpass's question, over window 8 (a?b??1m?c)`,
                `${lock}window 90 (kitty)`,
                `${lock}window 92, one the shell holds no record of`, `${lock}no window`,
                `${his}showing OUTRCH`]), JSON.stringify(over));
    }

    // A node out of reach refuses a wake at once, inside wake(), so that
    // refusal comes while its press decides and is held (SessionRow's
    // refusalTold); a press that then didn't go is opened for once goTo has
    // had its say, and one that went is marked went, by its own stamp, for
    // that press alone (#6519's twelfth round).
    function decides(outParked, out) {
        root.atOnce = [];
        root.refuseAtOnce = "OUTRCH";
        const outRefused = Sessions.wakeToGo(outParked, out);
        root.refuseAtOnce = "";
        expect("a wake refused at once comes while its press decides, opened for once it didn't go",
            outRefused === false
            && JSON.stringify(root.atOnce) === '["deciding","opened for OUTRCH"]'
            && Sessions.goneTo.deciding === undefined,
            JSON.stringify([outRefused, root.atOnce, Sessions.goneTo]));
        const unseen = find("NOWIN6");
        const napping = Object.assign({}, unseen, { presence: Object.assign({}, unseen.presence,
            { state: "parked" }) });
        root.atOnce = [];
        root.refuseAtOnce = "NOWIN6";
        const before = Date.now();
        const nappingWent = Sessions.wakeToGo(napping, unseen);
        root.refuseAtOnce = "";
        expect("one that went holds it, never opened for, its press marked went as stamped",
            nappingWent === true && JSON.stringify(root.atOnce) === '["deciding"]'
            && Sessions.goneTo.went === true && Sessions.goneTo.deciding === undefined
            && Sessions.goneTo.address === "NOWIN6" && Sessions.goneTo.at >= before,
            JSON.stringify([nappingWent, root.atOnce, Sessions.goneTo]));
        Sessions.goTo(unseen);
        expect("and the next press to it isn't marked went",
            Sessions.goneTo.went === undefined && Sessions.goneTo.address === "NOWIN6",
            JSON.stringify(Sessions.goneTo));
    }
    // The session whose wake the node refuses at once, while its press decides.
    property string refuseAtOnce: ""
    // What became of that refusal: whether it came while its press decided,
    // and whom a press that didn't go was opened for.
    property var atOnce: []

    // One pi's host runs, with no window: Go To views it by its node's
    // words, in a window named for it, once; niri's window by that name is
    // its own after; and one the node gives no words for is said.
    function hosts() {
        const hosted = {
            address: "HOSTED", here: true, window: null, kitty: null, held: null,
            attach: ["mycelium", "--realm", "harbour", "attach", "--host", "harbour-attended",
                "--session", "s-hosted"],
            presence: { hosted: { host: "harbour-attended", conversation: "s-hosted" },
                session: "s-hosted", addresses: ["HOSTED"] }
        };
        const before = Niri.spawns.length;
        Sessions.goTo(hosted);
        const viewed = Niri.spawned.join(" ");
        const hostedAsk = asked(viewed);
        // Titled before its words run, as pi's would be with no name or folder said.
        expect("a hosted one is viewed by its node's words, held, titled, in a window named for it",
            hostedAsk !== null && hostedAsk.classed === "pi-hosted.s-hosted"
            && hostedAsk.words === "mycelium --realm harbour holds add -- "
                + 'sh -c printf "\\033]2;%s\\007" "$0"; exec "$@" \u03c0 '
                + "mycelium --realm harbour attach --host harbour-attended --session s-hosted",
            viewed);
        Sessions.goTo(hosted);
        expect("viewed only once while its window comes, and asked again it says so",
            Niri.spawns.length === before + 1 && root.unhosted === "HOSTED"
            && root.unhostedWhy === "opening",
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(before).join("\n")}`);
        const record = { opened: "", kitty: null, presence: hosted.presence };
        const window = { id: 40, opened: "pi-hosted.s-hosted" };
        expect("its viewer is its window, by the name it opened with",
            Sessions.windowOf(record, {}, { "pi-hosted.s-hosted": [window] }) === window,
            JSON.stringify(Sessions.windowOf(record, {}, { "pi-hosted.s-hosted": [window] })));
        const listing = Niri.windows;
        Niri.windows = Object.assign({}, listing, { "40": window });
        Sessions.goTo(Object.assign({}, hosted, { window: window }));
        Niri.windows = listing;
        const raised = JSON.stringify(Niri.acted);
        expect("Go To raises its viewer", raised === '{"FocusWindow":{"id":40}}', raised);
        // No words to view it by is said as that, even while a viewer
        // asked for moments ago comes, as a row's Reopen says it.
        // Each that tells why it couldn't go answers false, so its caller
        // says it where Joel is (Agents' goToFor); one that went, true.
        const wordlessWent = Sessions.goTo(Object.assign({}, hosted, { address: "WORDLESS",
            attach: null }));
        expect("one with no words is said, never opened", wordlessWent === false
            && root.unhosted === "WORDLESS"
            && root.unhostedWhy === "hosted" && Niri.spawns.length === before + 1,
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawned.join(" ")}`);
        // One whose id no app id could carry has no viewer to raise, even
        // while niri lists a window that opened with no app id.
        const windows = Niri.windows;
        Niri.windows = Object.assign({}, windows, { "99": { id: 99, pid: 990, opened: "" } });
        Niri.acted = null;
        const unnamedWent = Sessions.goTo(Object.assign({}, hosted, { address: "UNNAMED",
            presence: Object.assign({}, hosted.presence, { session: "s unnamed" }) }));
        Niri.windows = windows;
        expect("one whose viewer can't be named raises no window, but is said",
            unnamedWent === false && Niri.acted === null && root.unhosted === "UNNAMED"
            && root.unhostedWhy === "unnamed"
            && Niri.spawns.length === before + 1,
            `${JSON.stringify(Niri.acted)} ${root.unhosted} ${root.unhostedWhy}`);
        // pi run here in another terminal: no window, kitty or holder.
        const elseWent = Sessions.goTo({ address: "ELSETERM", window: null, kitty: null,
            held: null, here: true, presence: { session: "s-elsewhere-term" } });
        expect("one in a terminal it can't reach is said, never a press that does nothing",
            elseWent === false && root.unreached === "ELSETERM"
            && Niri.spawns.length === before + 1,
            `${root.unreached} ${Niri.spawned.join(" ")}`);
        // Each Go To says whom it was asked for, and when, so its refusal can open the
        // launcher to answer that press alone (Agents' refusedGoing).
        expect("a Go To says whom it was asked for, just now",
            Sessions.goneTo.address === "ELSETERM" && Date.now() - Sessions.goneTo.at < 5000,
            JSON.stringify(Sessions.goneTo));
        // Parked here, woken by Go To, it reopens by its wake, so what goTo can't open
        // meanwhile is said while it wakes, which Agents leaves unsaid, and it went
        // (#6519's second review).
        const asleep = { address: "ASLEEPTERM", window: null, kitty: null, held: null,
            here: true, presence: { session: "s-asleep-term", state: "parked" } };
        root.wakingSaid = "-";
        const sleptWent = Sessions.wakeToGo(asleep, asleep);
        expect("one parked here, woken, went, its refusal said while it wakes",
            sleptWent === true && root.unreached === "ASLEEPTERM"
            && root.wakingSaid === "ASLEEPTERM" && Sessions.waking === "",
            JSON.stringify([sleptWent, root.unreached, root.wakingSaid, Sessions.waking]));
        root.wakingSaid = "-";
        Sessions.goTo(asleep);
        expect("and gone to with no wake, its refusal is said as one",
            root.wakingSaid === "", root.wakingSaid);
        // A row's own Reopen for one no host serves yet, as just after a
        // crash, views it by its entry's words to wait for its host, once
        // while that window comes; one whose entry gives none is said.
        const view = ["mycelium", "--realm", "harbour", "attach", "--host", "harbour-attended",
            "--session", "s-row-waiting"];
        // Reopen Them All kept a place for its viewer, Joel being on its
        // workspace then, as reopenViewer keeps one.
        // Workspace 5, which Joel isn't on, so viewKept would open its viewer
        // there by itself for as long as the place stays kept.
        Sessions.keepPlaces({ "s-row-waiting": { workspace: 5, column: 1, at: Date.now(),
            asked: true, there: true, waiting: view, named: "pi-hosted.s-row-waiting",
            title: "Reef" } });
        Sessions.reopen({ id: "s-row-waiting", cwd: "/tmp", title: "Reef", hosted: true, view });
        const rowAsk = asked(Niri.spawned.join(" "));
        expect("the walk's place for it stays while its viewer comes, so one never come "
            + "leaves a place to open it by", Sessions.keptPlaces["s-row-waiting"] !== undefined,
            JSON.stringify(Sessions.keptPlaces));
        expect("a row's Reopen with no host views it by its entry's words, to wait",
            Niri.spawns.length === before + 2 && rowAsk !== null
            && rowAsk.classed === "pi-hosted.s-row-waiting"
            && rowAsk.words === "mycelium --realm harbour holds add -- "
                + 'sh -c printf "\\033]2;%s\\007" "$0"; exec "$@" \u03c0 - Reef - tmp '
                + view.join(" "),
            Niri.spawns.slice(before).join("\n"));
        Sessions.reopen({ id: "s-row-waiting", cwd: "/tmp", title: "Reef", hosted: true, view });
        Sessions.reopen({ id: "s-row-wordless", cwd: "/tmp", hosted: true });
        expect("viewed once while it comes, and one with no words is said",
            Niri.spawns.length === before + 2 && root.unhosted === "s-row-wordless"
            && root.unhostedWhy === "hostless",
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(before).join("\n")}`);
        // A press must never do nothing: asked again while its viewer
        // comes, it says so.
        Sessions.reopen({ id: "s-row-waiting", cwd: "/tmp", title: "Reef", hosted: true, view });
        expect("asked again while its viewer comes, it says it's opening",
            Niri.spawns.length === before + 2 && root.unhosted === "s-row-waiting"
            && root.unhostedWhy === "opening", `${root.unhosted} ${root.unhostedWhy}`);
        // Its viewer comes, and Joel closes it: the walk's place went as
        // it came, so none opens by itself once he has.
        const reef = { id: 97, pid: 970, opened: "pi-hosted.s-row-waiting" };
        const unreefed = Niri.windows;
        Niri.windows = Object.assign({}, unreefed, { "97": reef });
        Niri.windowOpenedOrChanged(reef);
        const reefCame = Sessions.keptPlaces["s-row-waiting"] === undefined;
        Niri.windows = unreefed;
        Sessions.viewKept();
        expect("the walk's place goes as its viewer comes, so none opens by itself after "
            + "Joel closes it", reefCame && Niri.spawns.length === before + 2,
            `${JSON.stringify(Sessions.keptPlaces)} ${Niri.spawns.slice(before).join("\n")}`);
        // One with words but an id no app id could carry has no viewer to
        // open, and is said so, not as one with no words.
        Sessions.reopen({ id: "s row spaced", cwd: "/tmp", hosted: true, view });
        expect("one whose id can't name a viewer is said so, never opened",
            Niri.spawns.length === before + 2 && root.unhosted === "s row spaced"
            && root.unhostedWhy === "unnamed", `${root.unhosted} ${root.unhostedWhy}`);
        // A viewer niri lists is raised, never opened again.
        const shown = Niri.windows;
        Niri.windows = Object.assign({}, shown,
            { "77": { id: 77, pid: 770, opened: "pi-hosted.s-row-shown" } });
        Niri.acted = null;
        Sessions.reopen({ id: "s-row-shown", cwd: "/tmp", hosted: true, view });
        expect("a viewer niri lists is raised, not opened again",
            JSON.stringify(Niri.acted) === '{"FocusWindow":{"id":77}}'
            && Niri.spawns.length === before + 2,
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(before).join("\n")}`);
        // niri's list is the windows daemon's own, so one only this
        // file's index of the daemon lists while niri lists others is gone:
        // it's viewed afresh, never raised.
        const index = Sessions.niriWindows;
        Sessions.niriWindows = { pids: index.pids, opened: Object.assign({}, index.opened,
            { "pi-hosted.s-row-listed": [{ id: 78, opened: "pi-hosted.s-row-listed" }],
                "pi-hosted.s-row-stale": [{ id: 79, opened: "pi-hosted.s-row-stale" }] }) };
        Niri.acted = null;
        Sessions.reopen({ id: "s-row-listed", cwd: "/tmp", hosted: true, view });
        expect("one only the index lists while niri lists others is viewed afresh, not raised",
            Niri.acted === null && Niri.spawns.length === before + 3
            && asked(Niri.spawned.join(" "))?.classed === "pi-hosted.s-row-listed",
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(before).join("\n")}`);
        // While niri lists none, as before it has heard the daemon, the
        // index's is raised.
        Niri.windows = {};
        Sessions.reopen({ id: "s-row-listed", cwd: "/tmp", hosted: true, view });
        const fromIndex = JSON.stringify(Niri.acted);
        // But not while niri's own stream stands in for a daemon that
        // isn't answering, which leaves the index as it last stood.
        Niri.acted = null;
        Niri.standIn = true;
        Sessions.reopen({ id: "s-row-stale", cwd: "/tmp", hosted: true, view });
        Niri.standIn = false;
        Niri.windows = shown;
        Sessions.niriWindows = index;
        expect("while niri lists none, a viewer the windows daemon lists is raised",
            fromIndex === '{"FocusWindow":{"id":78}}' && Niri.spawns.length === before + 4,
            `${fromIndex} ${Niri.spawns.slice(before).join("\n")}`);
        expect("unless niri stands in for the daemon: the index's is viewed afresh, not raised",
            Niri.acted === null
            && asked(Niri.spawned.join(" "))?.classed === "pi-hosted.s-row-stale",
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(before).join("\n")}`);
        // Go To on one whose window the index names but niri doesn't list
        // views it afresh, rather than raising a window that's gone.
        const stale = { id: 41, opened: "pi-hosted.s-stale" };
        Sessions.goTo(Object.assign({}, hosted, { address: "STALE", window: stale,
            attach: view.slice(0, -1).concat(["s-stale"]),
            presence: Object.assign({}, hosted.presence, { session: "s-stale" }) }));
        expect("Go To on one whose window niri doesn't list views it afresh",
            Niri.acted === null && asked(Niri.spawned.join(" "))?.classed === "pi-hosted.s-stale",
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(before).join("\n")}`);
        // A row whose id begins with a dash, which mycelium's --session
        // could take for a flag, names no viewer.
        Sessions.reopen({ id: "-row", cwd: "/tmp", hosted: true, view });
        expect("a row whose id begins with a dash is said unnamed, never opened",
            root.unhosted === "-row" && root.unhostedWhy === "unnamed"
            && !Niri.spawns.some(one => one.includes("pi-hosted.-row")),
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(before).join("\n")}`);
        // A viewer no sessions kitty took, as opens-in-sessions.sh tells
        // the shell (Sessions' untaken), is no longer opening: the next Go
        // To asks for it again, rather than saying it's opening for 30 s.
        const untaken = Object.assign({}, hosted, { address: "UNTAKEN",
            attach: hosted.attach.slice(0, -1).concat(["s-untaken"]),
            presence: Object.assign({}, hosted.presence, { session: "s-untaken" }) });
        const untakenFrom = Niri.spawns.length;
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.goTo(untaken);
        Sessions.untaken("pi-hosted.s-untaken", String(Date.now()));
        // The press that asked saw no window, so the give-up is said.
        const untakenSaid = `${root.unhosted} ${root.unhostedWhy}`;
        expect("one no kitty took is said so, its press having opened nothing",
            untakenSaid === "UNTAKEN untaken", untakenSaid);
        Sessions.goTo(untaken);
        expect("one no kitty took is asked for again, not said as opening",
            Niri.spawns.length === untakenFrom + 2
            && Niri.spawns.slice(untakenFrom).every(one => one.includes("pi-hosted.s-untaken")),
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(untakenFrom).join("\n")}`);
        // A script that gave up late, started before the press that asked
        // again, leaves that newer ask coming, so a third press opens no
        // second viewer beside it.
        Sessions.untaken("pi-hosted.s-untaken", String(Date.now() - 60000));
        expect("a give-up older than the ask leaves it coming",
            Sessions.viewerComing("pi-hosted.s-untaken"),
            JSON.stringify(Sessions.attaching));
        // Any program of Joel's can call the handler, so only a time in ms
        // is a give-up's, and only a viewer's app id one the script asks
        // under: a join's ask, say, is left coming as it was.
        Sessions.untaken("pi-hosted.s-untaken", "1700000000%3N");
        const joining = "harbour:JOIN";
        Sessions.attaching = Object.assign({}, Sessions.attaching, { [joining]: Date.now() });
        Sessions.untaken(joining, String(Date.now()));
        expect("a give-up of no ms, or of no viewer's app id, takes nothing",
            Sessions.viewerComing("pi-hosted.s-untaken") && joining in Sessions.attaching,
            JSON.stringify(Sessions.attaching));
        const joined = Object.assign({}, Sessions.attaching);
        delete joined[joining];
        Sessions.attaching = joined;
        // One asked for by itself into a kept place, unfocused, as
        // viewKept asks, then pressed for while it comes: the press is
        // said opening, and the viewer takes the focus once it's listed,
        // since Joel asked for it.
        const pressed = Object.assign({}, hosted, { address: "PRESSED",
            attach: hosted.attach.slice(0, -1).concat(["s-pressed"]),
            presence: Object.assign({}, hosted.presence, { session: "s-pressed" }) });
        Sessions.viewWith(pressed.attach, "pi-hosted.s-pressed", { workspace: 5, column: 1 },
            "Pressed");
        Sessions.goTo(pressed);
        const heldPress = root.unhosted === "PRESSED" && root.unhostedWhy === "opening";
        const came = { id: 96, pid: 960, opened: "pi-hosted.s-pressed" };
        const uncome = Niri.windows;
        Niri.windows = Object.assign({}, uncome, { "96": came });
        Niri.acted = null;
        Niri.windowOpenedOrChanged(came);
        Niri.windows = uncome;
        expect("one pressed for while it comes takes the focus as it's listed",
            heldPress && JSON.stringify(Niri.acted) === '{"FocusWindow":{"id":96}}',
            `${heldPress} ${JSON.stringify(Niri.acted)}`);
        // A row's Reopen, being Joel's press, opens its viewer where Go To
        // would, home on its orchestrator's workspace, and focused once
        // it comes.
        Niri.acted = null;
        Sessions.reopen({ id: "s-row-led", cwd: "/tmp", hosted: true, orchestratedBy: "FARLED",
            view: view.slice(0, -1).concat(["s-row-led"]) });
        const ledOpened = Niri.acted?.OpenNextWindowOn;
        expect("a row's Reopen opens its viewer home, to be focused as it comes",
            ledOpened?.reference?.Id === 8 && ledOpened?.app_id === "pi-hosted.s-row-led"
            && Sessions.goingTo?.app === "pi-hosted.s-row-led",
            `${JSON.stringify(Niri.acted)} ${JSON.stringify(Sessions.goingTo)}`);
        holdsAlone();
    }

    // One the realm's node holds here with no window, as the void is once
    // it leaves pi's host (OSPHT4, 2026-11-12): Go To attaches its hold in
    // a new window of the sessions' kitty, where niri opens one, focused,
    // and only once while that window comes.
    function holdsAlone() {
        const alone = {
            address: "ALONE7", here: true, window: null, kitty: null, held: "hold-7",
            presence: { session: "s-alone", addresses: ["ALONE7"] }
        };
        const before = Niri.spawns.length;
        Sessions.goTo(alone);
        const attached = asked(Niri.spawned.join(" "));
        expect("Go To attaches one held alone in a window of its own, where niri opens one",
            attached !== null && /^pi-session\.\d+$/.test(attached.classed)
            && attached.words === 'zsh -lic exec mycelium --realm "$0" attach "$1" harbour hold-7'
            && !Niri.spawned.includes("XDG_ACTIVATION_TOKEN"), Niri.spawned.join(" "));
        Sessions.goTo(alone);
        expect("attached only once while its window comes", Niri.spawns.length === before + 1,
            Niri.spawns.slice(before).join("\n"));
    }

    // One the node says is parked is listed apart, never running, however
    // its record reads; Wake asks the node to wake it, saying nothing, and
    // talking to it asks the node to steer its inbox, which wakes it too,
    // so the shell starts no program for either.
    function parks() {
        expect("only those the node says are parked are parked",
            parkedAs() === "DOZER4 NAPPER", parkedAs());
        // Those the node says are closed, one whose record says parked
        // among them, the latest first, by id when they ended at once, each
        // saying when it ended as the node's number, never a time written
        // out for the launcher to read back.
        const closed = Sessions.closed;
        expect("closed, as the node says each is",
            closed.map(one => one.id).join(" ") === "s-ENDED3 s-STALE7 s-WOKEN8",
            JSON.stringify(closed.map(one => one.id)));
        expect("each saying when it ended, and its address",
            closed.every(one => typeof one.ended === "number" && one.ended > 0
                && one.endedAt === undefined) && closed[0].address === "ENDED3",
            JSON.stringify(closed[0]));
        const napper = Sessions.parkedAs("NAPPER");
        expect("one parked is named by its record, in the window its holder keeps",
            napper.title === "Napper" && napper.window?.id === 22, JSON.stringify(napper));
        // The cutover wakes a parked one to move it, so where its window
        // sits is kept first, as a running one's is.
        expect("a parked session's window kept", Sessions.keepPlace("s-NAPPER") === "kept"
            && JSON.stringify(Sessions.keptPlaces["s-NAPPER"] ?? null).startsWith(
                '{"workspace":5,"column":1,'), JSON.stringify(Sessions.keptPlaces));
        // And one whose kitty opened its window with no app id, as the
        // oldest sessions' did, by the one window niri shows of its kitty.
        expect("a parked session's window kept by its kitty",
            Sessions.keepPlace("s-DOZER4") === "kept"
            && JSON.stringify(Sessions.keptPlaces["s-DOZER4"] ?? null).startsWith(
                '{"workspace":8,"column":3,'), JSON.stringify(Sessions.keptPlaces));
        // A sleep keeps its place marked so, for its window to open there
        // again as it wakes.
        expect("a sleeper's window kept as it goes to sleep",
            Sessions.keepPlaceAsleep("s-NAPPER") === "kept"
            && Sessions.keptPlaces["s-NAPPER"]?.slept === true,
            JSON.stringify(Sessions.keptPlaces));
        sleepsHosted();
        // Woken by Joel, as a quest's Return or a Go To wakes it, its kept
        // place is marked asked, so its window opens there as it wakes; a
        // wake nobody asked for opens none (Viewers.viewersDue).
        Sessions.keepPlaces({ "s-NAPPER": { workspace: 5, column: 1, at: 0, slept: true,
            asleep: true } });
        wokeAt = Niri.spawns.length;
        Sessions.wake(napper);
        const marked = Sessions.keptPlaces["s-NAPPER"] ?? null;
        expect("a holder's sleeper Joel wakes has its place asked for, from now",
            marked?.asked === true && marked.at > 0 && marked.workspace === 5,
            JSON.stringify(marked));
        Sessions.keepPlaces({});
        Sessions.talk("napper", "what now?");
        // One parked here that the node can't wake, its holder gone, is
        // reopened where it left off, since Joel asked for it and nothing
        // else will wake it; one parked on another machine never is, as
        // that would run it twice, nor one fenced by a word no fence goes by,
        // which could come back unfenced, nor one running here already. One
        // fenced strict comes back by its id under its own fence.
        const orphan = { address: "ORPHAN", here: true, window: null, held: null,
            folder: "/tmp", presence: { session: "s-orphan", state: "parked",
                quest: "QEST-ORPHAN", addresses: ["ORPHAN"], fence: "none" } };
        const like = (address, session, more) => Object.assign({}, orphan, { address,
            presence: Object.assign({}, orphan.presence, { session, addresses: [address] },
                more) });
        Sessions.wake(like("FENCED", "s-fenced", { fence: "sandbox" }));
        Sessions.wake(like("WARDED", "s-warded", { fence: "strict" }));
        // And one fenced by the fence's own word, which comes back under it,
        // never under strict; and one whose presence names no fence, which
        // says nothing of how it ran, so it stays asleep, said so.
        Sessions.wake(like("HEDGED", "s-hedged", { fence: "fence" }));
        Sessions.wake(like("UNSAID", "s-unsaid", { fence: undefined }));
        Sessions.wake(like("ALIVE", "s-LIVE01"));
        Sessions.wake(orphan);
        // Woken again before pi is up, it opens no second.
        Sessions.wake(orphan);
        // One with no session file is never started afresh in its place,
        // though its folder is there.
        Sessions.wake(Object.assign({}, orphan, { address: "NOFILE",
            folder: `${root.state}/trees/karst`,
            presence: Object.assign({}, orphan.presence, { session: "s-nofile",
                quest: "QEST-NOFILE", addresses: ["NOFILE"] }) }));
        Sessions.wake(Object.assign(like("STRAY", "s-stray"), { here: false }));
    }

    // One asleep in pi's host with no window wakes as it's viewed, which the
    // node's wake can't do: Wake views it where its window was as it went
    // to sleep, asking the node nothing, and lets that place go.
    function sleepsHosted() {
        const sleeper = {
            address: "SLEEPER", here: true, window: null, kitty: null, held: null,
            attach: ["mycelium", "--realm", "harbour", "attach", "--host", "harbour-attended",
                "--session", "s-sleeper"],
            presence: { hosted: { host: "harbour-attended", conversation: "s-sleeper" },
                session: "s-sleeper", state: "parked", addresses: ["SLEEPER"] }
        };
        Sessions.keepPlaces({ "s-sleeper": { workspace: 5, column: 2, at: 0, slept: true,
            asleep: true } });
        const before = Niri.spawns.length;
        const steered = steers.length;
        Sessions.wake(sleeper);
        const viewed = asked(Niri.spawns.slice(before).join(" "));
        expect("Wake views one asleep in pi's host, in a window named for it",
            viewed !== null && viewed.classed === "pi-hosted.s-sleeper",
            Niri.spawns.slice(before).join(" | "));
        const where = JSON.stringify(Niri.acted);
        expect("where its window was as it went to sleep", where
            === '{"OpenNextWindowOn":{"app_id":"pi-hosted.s-sleeper","reference":{"Id":5},'
            + '"column":2}}', where);
        expect("asking the node nothing", steers.length === steered,
            JSON.stringify(steers.slice(steered)));
        expect("and letting its place go", Sessions.keptPlaces["s-sleeper"] === undefined,
            JSON.stringify(Sessions.keptPlaces));
        // A wake is Joel's press, so a give-up is said to it (untaken),
        // and one pressed again while its viewer comes is said opening,
        // as Go To's is, rather than met with nothing.
        expect("a wake is told if no kitty takes its window",
            Sessions.pressedFor["pi-hosted.s-sleeper"]?.address === "SLEEPER",
            JSON.stringify(Sessions.pressedFor["pi-hosted.s-sleeper"] ?? null));
        const goingBefore = Sessions.goingTo;
        root.unhosted = "";
        root.unhostedWhy = "";
        const wokeAgain = Niri.spawns.length;
        Sessions.wake(sleeper);
        expect("and woken again while it comes, is said opening, asking none",
            root.unhosted === "SLEEPER" && root.unhostedWhy === "opening"
            && Niri.spawns.length === wokeAgain,
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(wokeAgain).join(" | ")}`);
        Sessions.goingTo = goingBefore;

        // Go To on one (Agents' and For You's Deal With It alike) leaves
        // the waking to goTo's viewer, which opens where Joel is, focused,
        // rather than where it slept, holding goTo's off while it came.
        const dreamer = Object.assign({}, sleeper, {
            address: "DREAMER",
            attach: sleeper.attach.slice(0, -1).concat(["s-dreamer"]),
            presence: Object.assign({}, sleeper.presence, {
                hosted: { host: "harbour-attended", conversation: "s-dreamer" },
                session: "s-dreamer", addresses: ["DREAMER"] })
        });
        Sessions.keepPlaces({ "s-dreamer": { workspace: 5, column: 2, at: 0, slept: true,
            asleep: true } });
        const goneAt = Niri.spawns.length;
        Niri.acted = null;
        Sessions.wakeToGo(dreamer, dreamer);
        const opened = Niri.spawns.slice(goneAt);
        expect("Go To on one asleep in pi's host opens one viewer where Joel is",
            opened.length === 1 && asked(opened[0])?.classed === "pi-hosted.s-dreamer"
            && !JSON.stringify(Niri.acted).includes('"reference":{"Id":5}'),
            `${opened.join(" | ")} ${JSON.stringify(Niri.acted)}`);
        // Its closed window still named by the windows daemon's index alone,
        // which niri, its list trusted, no longer lists, it's as windowless.
        const unlisted = Object.assign({}, dreamer, { window: { id: 4040, pid: 500 } });
        expect("one whose window only the index names is still woken by viewing alone",
            Sessions.trustsNiri() && !("4040" in Niri.windows)
            && Sessions.wokenByViewing(unlisted), JSON.stringify(Object.keys(Niri.windows)));
        Sessions.keepPlaces({});
    }

    // Whether the node was asked to wake the one parked, and then to steer
    // it the words talked to it, with nothing run by the shell for either.
    property int wokeAt: -1
    function talked() {
        const told = steers.filter(one => one.ask.address === "NAPPER")
            .map(one => one.ask.steer);
        if (wokeAt < 0 || told.length < 2)
            return false;
        expect("Wake asks the node to wake the one parked, saying nothing",
            told[0].act === "wake" && told[0].from === "joel" && told[0].text === undefined
            && told[0].id === undefined, JSON.stringify(told[0]));
        expect("talking to one parked asks the node to steer it",
            told[1].text === "what now?" && told[1].from === "joel"
            && told[1].act === undefined, JSON.stringify(told[1]));
        // Later stages start sessions, so only what would write a file is
        // looked for.
        expect("and the shell writes nothing itself for either",
            !Niri.spawns.slice(wokeAt).some(one => one.includes("printf")
                || one.includes(".wake") || one.includes("/steer/")),
            Niri.spawns.slice(wokeAt).join(" | "));
        return true;
    }

    // Why each that didn't open as asked didn't, as its caller is told:
    // the id, the folder gone and where it started afresh instead.
    property var unopened: []
    // What Reopen Them All's walk said it found, reading by reading.
    property var tallied: []
    // Whether s-uncounted, its folder gone, was found so, though its walk
    // counts nothing; s-counted found so is the walk's first reading.
    property bool uncountedGone: false
    function tally(now) {
        tallied = tallied.concat([`${now.gone} gone, ${now.reopened} reopened`]);
        Qt.callLater(root.check);
    }
    function told(id) {
        return (cwd, startedIn) => {
            unopened = unopened.concat([`${id} ${cwd} ${startedIn}`]);
            Qt.callLater(root.check);
        };
    }

    // The sessions another boot's end took away are offered as the agents
    // daemon serves them, in its order, the last boot's apart from those
    // carried or given back, and the boot they're of known; each reopens
    // in its own window and folder, held, and one whose folder is gone
    // since opens nowhere, never in the home folder. A closed session
    // resumes in the folder its own record says, which needn't be the
    // home folder; one whose folder is gone starts its quest afresh in
    // the quest's start folder, or nowhere when it has none.
    function lastBoot() {
        expect("the last boot's, one hosted among them, in the daemon's order",
            Sessions.lastBoot.map(one => one.id).join(" ")
                === "s-before s-fresh s-given-back s-hosted s-far",
            JSON.stringify(Sessions.lastBoot));
        expect("the carried and given back apart, in its order",
            Sessions.apart.map(one => one.id).join(" ") === "s-ferry s-freed s-ferried",
            JSON.stringify(Sessions.apart));
        expect("the last boot's, then those apart", Sessions.toReopen.map(one => one.id).join(" ")
            === "s-before s-fresh s-given-back s-hosted s-far s-ferry s-freed s-ferried",
            JSON.stringify(Sessions.toReopen));
        // Each says the way it came, as the walk reads it (Reopening.satHere),
        // which decides whether one kept nowhere comes back without a window
        // (Reopening.broughtBack). On 2026-11-21 it was dropped, so two kept
        // nowhere got windows.
        expect("each says the way it came",
            Sessions.lastBoot.every(Reopening.satHere)
            && Sessions.apart.every(one => one.way !== undefined && !Reopening.satHere(one)),
            JSON.stringify(Sessions.toReopen.map(one => [one.id, one.way])));
        // s-given-back's entry says `windowless` as the daemon serves it,
        // a field the restore list could come to carry: only a hand-over's
        // word asks for no window, so none comes in on an entry served.
        expect("no word to open no window comes in on one the daemon serves",
            Sessions.toReopen.every(one => one.windowless === false),
            JSON.stringify(Sessions.toReopen.map(one => [one.id, one.windowless])));
        expect("the boot they're of, which places are kept by",
            Sessions.restoring.boot === "an-earlier-boot", JSON.stringify(Sessions.restoring));
        // Where that boot's windows sat, as the daemon keeps it, never
        // kept here.
        expect("the places kept are the daemon's",
            Sessions.arrangement["an-earlier-boot"]?.["s-elsewhere"]?.workspace === 2
            && Sessions.arrangedOthers["an-earlier-boot"]?.[0]?.app === "slack"
            && Sessions.arrangedBefore() === "an-earlier-boot",
            JSON.stringify(Sessions.arrangement));
        Sessions.lastBoot.forEach(one => Sessions.reopen(one, told(one.id)));
        // One held elsewhere is joined again once, however often asked.
        Sessions.reopen(Sessions.lastBoot.find(one => one.id === "s-far"), told("s-far"));
        Sessions.resume("s-kept", "QEST-KEPT", "/tmp", told("s-kept"));
        Sessions.resume("s-gone", "QEST-GONE", root.state, told("s-gone"));
        Sessions.resume("s-gone", "QEST-NONE", "", told("s-none"));
        // One whose id is no plain word names no session, though a file
        // is there by that name (sessions-state.sh): it's never said in a
        // shell's words, and starts afresh on its quest as one with no
        // session file does.
        Sessions.resume("s;worded", "QEST-WORDED", "/tmp", told("s-worded"));
        // A walk begun with nothing to count, as the harness begins one,
        // holds s-uncounted, its folder gone, so Reopen Them All's lists
        // below join a walk with no tally of their own, and their count
        // is the one they bring; s-uncounted counts in none.
        Sessions.reopenAll([{ id: "s-uncounted", cwd: "/gone/s-uncounted" }], () => {
            root.uncountedGone = true;
            Qt.callLater(root.check);
        }, id => null, undefined);
        // Asked as the launcher asks, with no places of its own, the walk
        // takes the daemon's: the boot being restored kept places, so one
        // that sat here kept nowhere had no window, and comes back held.
        // Asked first, since niri here opens no window for the next to
        // wait on.
        Sessions.reopenAll([{ id: "s-unkept", cwd: "/tmp", way: "boot" }], told("s-unkept"),
            undefined, Sessions.carryOn, root.tally);
        // Handed over to open no window, as the portal's u hands back a
        // cell closed there: no walk of Reopen Them All's, and nothing
        // kept nowhere, yet it comes back held as s-unkept does. Neither
        // keeps the walk waiting on a window, being begun with none; that
        // a hand-over without the word still opens one is the lock's case
        // (sessions-behind-the-lock.qml). Whose word had each begun so is
        // told by the journal alone, the spawn reading the same for both,
        // so the check reads it there (sessions-heard.sh).
        const heldOver = Sessions.handedOver(JSON.stringify({ sessions: [
            { id: "s-windowless", cwd: "/tmp", window: false }] }));
        expect("one handed over to open no window is taken", heldOver === "taken", heldOver);
        // Handed over again with no word of a window while the walk has it
        // queued to open none, s-unkept stays as the walk has it, begun once
        // and held, as the case below reads; and one parked here, handed
        // over to open none, is woken as it is. Each answer is "taken" all
        // the same, so what was left is said in the journal, read there too.
        const overAgain = Sessions.handedOver(JSON.stringify({ sessions: [
            { id: "s-unkept", cwd: "/tmp" }, { id: "s-DOZER4", cwd: "/tmp", window: false }] }));
        expect("one queued already, and one parked here, handed over are taken",
            overAgain === "taken", overAgain);
        // Reopen Them All asks niri for its screens first, and niri here
        // never answers, as it doesn't a request it refused. Given before
        // it would, Sessions joins each list to the one walk after, and
        // they count as one. s-counted, its folder gone, is found so as
        // s-unkept is begun, before s-patient, whose window niri never
        // opens; s-patient follows by the walk's pace. s-counted is given
        // as Agents' row gives its list, through reopenThemAll with only
        // its list and tell, which hands its own words to reopenAll in
        // another order and arms the earlier boot's other windows to go
        // back, Slack's, which no window here is; s-patient isn't, since
        // it would open told to carry on, and its spawn is known by ending
        // at its id.
        Sessions.reopenThemAll([{ id: "s-counted", cwd: "/gone/s-counted" }], root.tally);
        expect("Reopen Them All arms the earlier boot's windows to go back",
            Sessions.puttingBack?.kept?.[0]?.app === "slack",
            JSON.stringify(Sessions.puttingBack));
        // Disarmed again, since no window here is Slack's to put back, so
        // no later case inherits it.
        Sessions.puttingBack = null;
        // One the list names by a flag's words goes ahead of it, which is
        // left out of the walk and its count, since the walk would say it
        // in a shell's words. One so named that another machine holds is
        // joined and counted, since its entry's words say no id.
        const farDashed = ["ssh", "-t", "lighthouse", "mycelium", "attach", "FARDSH"];
        Sessions.reopenAll([{ id: "-dashed", cwd: "/tmp" }, { id: "s-patient", cwd: "/tmp" },
            { id: "-far", cwd: "", machine: "lighthouse", address: "FARDSH", attach: farDashed }],
            told("s-patient"), id => null, undefined, root.tally);
        patience.start();
    }
    // Saying what the walk still waits on, since s-unkept opened in a
    // window would hold s-patient up as niri's answer would.
    Timer {
        id: patience
        interval: 12000
        onTriggered: {
            if (!Niri.spawns.some(one => one.endsWith(" pi --session s-patient")))
                root.fail("Reopen Them All waited on niri's answer for good, or on "
                    + `${Sessions.reopening?.waiting?.id ?? "nothing"}'s window`);
        }
    }

    readonly property string kitty: "sessions --directory"
    // Every window of the sessions' kitty is asked through the shell's one
    // opening script, which tells its kitty and its process the same class,
    // so a spawn reads as that script, the socket, the class and the words.
    readonly property string scope: `sh ${Sessions.opening} `
    // A join's words run under the script that says how they end, then the
    // session's address.
    readonly property string ends: `sh ${Sessions.joinEnds} `
    function asked(command) {
        const at = command.indexOf(scope);
        if (at < 0)
            return null;
        const [socket, classed, ...words] = command.slice(at + scope.length).split(" ");
        return { socket: socket, classed: classed, words: words.join(" ") };
    }
    // The words the sessions' kitty is asked to open, or "" for anything
    // not asked of it.
    function inSessions(command) {
        const one = asked(command);
        return one === null ? "" : `sessions ${one.words}`;
    }
    function reopening() {
        const kitties = Niri.spawns.map(command => inSessions(command))
            .filter(command => command.startsWith("sessions ") && !command.includes("attach r-far")
                && !command.includes("attach --host") && !command.includes('attach "$1"')
                && !command.startsWith("sessions /bin/portal "));
        // Six reopened at once, the three woken that no holder keeps, and
        // the one joined again whose id is no plain word.
        if (kitties.length < 11 || unopened.length < 3 || !steered || !talked()
            || !kitties.some(one => one.endsWith(" pi --session s-orphan"))
            || root.unfiled === "" && !Niri.spawns.some(one => one.includes("QEST-NOFILE"))
            || !("FENCED" in root.asleep) && !Niri.spawns.some(one => one.includes("s-fenced"))
            || !kitties.some(one => one.endsWith(" pi --session s-warded"))
            || !kitties.some(one => one.endsWith(" pi --session s-hedged"))
            || !("UNSAID" in root.asleep) && !Niri.spawns.some(one => one.includes("s-unsaid"))
            || !Niri.spawns.some(one => one.includes("s-unkept")) || tallied.length === 0
            || !Niri.spawns.some(one => one.includes("s-windowless"))
            || !uncountedGone)
            return;
        // Chosen as each list was given, before niri said its screens,
        // the tally would count each list alone, "1 gone, 0 reopened"
        // (core.nix#6126's round 3); and left with the walk they join,
        // which counts nothing, it would tell none.
        // One named by no plain word is in no count, and one so named
        // that another machine holds is.
        expect("lists given before the walk begins count as one walk, less one unworded",
            tallied.join("; ") === "1 gone, 3 reopened", tallied.join("; "));
        expect("one the daemon's boot kept nowhere comes back held, with no window",
            Niri.spawns.filter(one => one.includes(" pi --session s-unkept ")).length === 1
            && Niri.spawns.some(one => one.includes(" pi --session s-unkept ")
                && one.includes('holds add --detached --folder "$1" -- '))
            && !kitties.some(one => one.includes("s-unkept")), Niri.spawns.join("\n"));
        expect("one handed over to open no window comes back held, with none, told nothing",
            Niri.spawns.filter(one => one.includes(" pi --session s-windowless")).length === 1
            && Niri.spawns.some(one => one.includes(" pi --session s-windowless zsh /tmp")
                && one.includes('holds add --detached --folder "$1" -- '))
            && !kitties.some(one => one.includes("s-windowless")), Niri.spawns.join("\n"));
        expect("one parked that no holder keeps is reopened where it left off, once",
            kitties.filter(one => one.startsWith(`${kitty} ${state}/trees/karst zsh -lic `)
                && one.endsWith(" pi --session s-orphan")).length === 1, kitties.join("\n"));
        expect("and one with no session file is never started afresh, said as refused",
            !Niri.spawns.some(one => one.includes("s-nofile") || one.includes("QEST-NOFILE"))
            && root.unfiled.startsWith("NOFILE isn't parked"),
            `${root.unfiled}: ${Niri.spawns.join("\n")}`);
        expect("and one parked elsewhere never is, said as the node refused it",
            !Niri.spawns.some(one => one.includes("s-stray"))
            && root.strayed === "STRAY isn't parked with a holder to wake it this boot",
            `${root.strayed}: ${Niri.spawns.join("\n")}`);
        // Said as the Wake refused, so only a row becoming woken is taken
        // back for it (Agents' onUnsteered), never one a talk refused.
        expect("and its refusal names the act refused, a wake", root.strayedAct === "wake",
            root.strayedAct);
        expect("as one that couldn't be reopened does", root.unfiledAct === "wake",
            root.unfiledAct);
        expect("one fenced strict reopens by its id, PI_SANDBOX its own fence",
            kitties.filter(one => one.startsWith(
                `${kitty} ${state}/trees/karst env PI_SANDBOX=strict zsh -lic `)
                && one.endsWith(" pi --session s-warded")).length === 1, kitties.join("\n"));
        expect("one fenced by the fence's word reopens by its id under that word",
            kitties.filter(one => one.startsWith(
                `${kitty} ${state}/trees/karst env PI_SANDBOX=fence zsh -lic `)
                && one.endsWith(" pi --session s-hedged")).length === 1, kitties.join("\n"));
        // Each said as one that might come back unfenced, once, never as the
        // node's refusal, which blames only the holder it lacks.
        expect("nor one whose presence names no fence, said as one it might bring back unfenced",
            !Niri.spawns.some(one => one.includes("s-unsaid"))
            && root.asleep.UNSAID === "unfenced", `${JSON.stringify(root.asleep)}: `
                + Niri.spawns.join("\n"));
        expect("nor one fenced by a word no fence goes by, said so too",
            !Niri.spawns.some(one => one.includes("s-fenced"))
            && root.asleep.FENCED === "unfenced", `${JSON.stringify(root.asleep)}: `
                + Niri.spawns.join("\n"));
        expect("nor one running here already",
            !Niri.spawns.some(one => one.endsWith(" pi --session s-LIVE01")),
            Niri.spawns.join("\n"));
        // Each window is opened with an app id of its own, which its process
        // is told, so the node's record of what it holds names it as niri
        // lists it; a hosted one's viewer, a sleeper's, a waiting row's and
        // one whose viewer niri no longer lists too, by its session's id.
        // One no kitty took is asked for again once, by the id it was first.
        const asks = Niri.spawns.map(command => asked(command)).filter(one => one !== null);
        const untaken = asks.filter(one => one.classed === "pi-hosted.s-untaken").length;
        // The portal opened on a cell goes by that cell's address, a session's
        // number behind a 0: asked for once, once more after its window
        // closed, and again after no kitty took it (portals).
        const portal = "pi-session.0001020009700114000970011900121";
        const ported = asks.filter(one => one.classed === portal).length;
        const named = asks.filter(one => one.classed !== "pi-hosted.s-untaken"
            && one.classed !== portal).map(one => [one.classed]);
        const socket = `${Quickshell.env("XDG_RUNTIME_DIR")}/pi-sessions/kitty.sock`;
        const viewed = "hosted|sleeper|dreamer|stale|row-waiting|row-listed|row-stale|untaken"
            + "|pressed|row-led";
        const own = new RegExp(`^pi-((session|spawned)\\.\\d+|hosted\\.s-(${viewed}))$`);
        expect("each window is asked of the sessions' socket with an app id of its own",
            asks.every(one => one.socket === socket && own.test(one.classed))
            && new Set(named.map(([told]) => told)).size === named.length && untaken === 2
            && ported === 3,
            `${untaken} ${ported} ${JSON.stringify(asks.map(one => [one.socket, one.classed]))}`);
        // What the script does with them is its own case's
        // (the-sessions-kitty-is-asked-only-its-own-way).
        expect("each is opened by the script beside the shell's files",
            Sessions.opening.endsWith("/opens-in-sessions.sh")
            && !Sessions.opening.startsWith("file:"), Sessions.opening);
        // Numbered on from when this shell started, so a shell started again,
        // as every switch does, names none as a window still open from before.
        const numbers = named.map(([told]) => /\.(\d+)$/.exec(told ?? ""))
            .filter(number => number !== null).map(number => Number(number[1]));
        expect("each window numbered past the moment its shell started",
            numbers.length > 0 && Math.abs(Date.now() - Sessions.startedAt) < 10 * 60 * 1000
                && numbers.every(number => number > Sessions.startedAt),
            `${Sessions.startedAt}: ${numbers.join(" ")}`);
        // Held as every start is, by the realm's node where there is one.
        const opened = command => kitties.some(one => one.startsWith(command[0])
            && one.endsWith(command[1]));
        // A start its record says that isn't the fence, or isn't a word,
        // is never passed on; a fence that isn't a word comes back as the
        // harness ran it, under the fence, so it never comes back unfenced.
        expect("reopened in its own window and folder, started with nothing it can't be",
            opened([`${kitty} /tmp env PI_SANDBOX=fence zsh -lic `, " pi --session s-before"]),
            kitties.join("\n"));
        // Started again with its fence, so it never comes back unfenced.
        expect("one pi never saved started under its own id, its quest loaded, fenced", opened([
            `${kitty} /tmp env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-FRESH PI_SANDBOX=fence `
                + "PI_SPAWNER=on zsh -lic ", " pi --session-id s-fresh"]), kitties.join("\n"));
        expect("reopened though niri never said its screens",
            opened([`${kitty} /tmp zsh -lic `, " pi --session s-patient"]), kitties.join("\n"));
        expect("resumed in the folder its record says",
            opened([`${kitty} ${state}/trees/karst zsh -lic `, " pi --session s-kept"]),
            kitties.join("\n"));
        expect("its folder gone, its quest started afresh in the quest's",
            opened([`${kitty} ${state} env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-GONE zsh -lic `, " pi"]),
            kitties.join("\n"));
        expect("one held elsewhere joined again by its words, in its folder here",
            kitties.includes(`${kitty} /tmp ${ends}FARLST ssh -t lighthouse mycelium attach s-far`),
            kitties.join("\n"));
        expect("one whose id is no plain word started afresh on its quest, its file unread",
            opened([`${kitty} /tmp env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-WORDED zsh -lic `, " pi"])
            && !kitties.some(one => one.includes("s;worded")), kitties.join("\n"));
        expect("one a list named by no plain word was never said to a shell",
            !Niri.spawns.some(one => one.includes("-dashed")), Niri.spawns.join("\n"));
        expect("one so named that another machine holds was joined by its own words",
            kitties.filter(one => one.endsWith(" mycelium attach FARDSH")).length === 1,
            kitties.join("\n"));
        expect("eleven opened, none in the home folder nor a gone one", kitties.length === 11
            && !kitties.some(one => one.includes(`--directory ${Quickshell.env("HOME")} `)
                || one.includes("given-back") || one.includes("QEST-NONE")),
            kitties.join("\n"));
        expect("each not opened as asked told why", JSON.stringify(unopened.slice().sort())
            === JSON.stringify(["s-given-back /given-back ",
                `s-gone ${state}/trees/given-back ${state}`, `s-none ${state}/trees/given-back `]),
            JSON.stringify(unopened));
        // Forgetting one, the daemon is asked, which keeps it, by pi's id
        // for it, since the ask's own id is the interface's.
        stage = "forgetting";
        // As a shell started past the daemon's hour stands: LIVE01's ask
        // held as its file is read, which asks nothing, and which this
        // daemon never says is put off. Only the daemon's records moving
        // asks it, as at an hour's end, when nothing else moves: its next
        // words, of the one forgotten, do, and those of the last boot's
        // ask nothing more.
        Sessions.wantsAgain = {};
        Sessions.wantsLeft = { LIVE01: { known: Sessions.wantKnown("LIVE01"), kind: "question",
            at: Date.now() } };
        Sessions.forgetReopen({ id: "s-ferried" });
    }

    // Past the daemon's hour for an ask he put off, it says the ask is put
    // off no longer, and Agents' own row for it needed him again while For
    // You stayed quiet: the shell asks the daemon to put that ask off
    // again, once for each time it's let go (WantsLeft.js's again). What
    // the shell itself then asks is read as the daemon's records next move
    // (forgetting).
    function putOffAgain() {
        const asks = (left, records, asked) =>
            JSON.stringify(WantsLeft.again(left, records, asked));
        const stands = { A: { known: "A ask-1", wants: "question" } };
        const held = { A: { known: "A ask-1", putOff: true } };
        const left = { A: { known: "A ask-1", kind: "question", at: 1, mark: "" } };
        const named = { "A ask-1": "A" };
        expect("an ask put off that the daemon says isn't is asked of it again, once",
            JSON.stringify([asks(left, stands, {}), asks(left, stands, named)])
                === JSON.stringify([
                    '{"ask":[{"address":"A","known":"A ask-1"}],"asked":{"A ask-1":"A"},'
                        + '"stood":{}}',
                    '{"ask":[],"asked":{"A ask-1":"A"},"stood":{}}']),
            JSON.stringify([asks(left, stands, {}), asks(left, stands, named)]));
        // One of its kind raised anew stays out of For You until what it
        // asks is new, and the daemon is asked nothing of it where it
        // offers no answers and says no sum: what a session says as its turn
        // ends is new words each time, so the shell only holds it to be
        // the one he put off, and Agents' row is the place that says
        // what is so. Asked for by the name it stands under, a new
        // question needed him on no surface (a council, 2026-12-12; one
        // shown to be the call he put off is asked for, wants-left.qml).
        const none = '{"ask":[],"asked":{},"stood":{}}';
        const anew = { A: { known: "A ask-2", wants: "question", since: "1970-01-01T00:00:00Z" } };
        // Each session's ask is its own: one asked for already stays so
        // as another comes due, and both due are both asked for.
        const both = { A: left.A,
            B: { known: "B ask-1", kind: "question", at: 1, mark: "" } };
        const others = Object.assign({ B: { known: "B ask-1", wants: "question" } }, stands);
        expect("an ask due is asked for and one of another session asked already is not again",
            JSON.stringify([asks(both, others, { "B ask-1": "B" }), asks(both, others, {})])
                === JSON.stringify([
                    '{"ask":[{"address":"A","known":"A ask-1"}],'
                        + '"asked":{"A ask-1":"A","B ask-1":"B"},"stood":{}}',
                    '{"ask":[{"address":"A","known":"A ask-1"},{"address":"B","known":"B ask-1"}],'
                        + '"asked":{"A ask-1":"A","B ask-1":"B"},"stood":{}}']),
            JSON.stringify([asks(both, others, { "B ask-1": "B" }), asks(both, others, {})]));
        // Each thing a session asks is its own too: the first he put
        // off and a look beside it, the daemon's hour over for the look
        // alone, and the look alone is asked for.
        const pair = { A: [left.A,
            { known: "A look-1", kind: "approval", at: 2, mark: "" }] };
        const beside = { A: { known: "A ask-1", wants: "question", putOff: true,
            also: [{ known: "A look-1", wants: "approval", putOff: false }] } };
        expect("of two things he put off of one session, the one the daemon says isn't "
            + "put off is asked for, by its own name",
            asks(pair, beside, {})
                === '{"ask":[{"address":"A","known":"A look-1"}],"asked":{"A look-1":"A"},'
                    + '"stood":{}}',
            asks(pair, beside, {}));
        // One the daemon wasn't there to hear is held as asked no longer,
        // by its session in either case and by that name alone.
        const unheard = [
            WantsLeft.unheard({ "A ask-1": "A", "B ask-1": "B" }, "a", "A ask-1"),
            WantsLeft.unheard({ "A ask-2": "A" }, "A", "A ask-1"),
            WantsLeft.unheard({ "A ask-1": "B" }, "A", "A ask-1"),
            WantsLeft.unheard(null, "A", "")];
        expect("an ask unheard is held as asked no longer, and one of another name, or "
            + "another session's, still is",
            JSON.stringify(unheard)
                === '[{"B ask-1":"B"},{"A ask-2":"A"},{"A ask-1":"B"},{}]',
            JSON.stringify(unheard));
        expect("one of its kind raised anew that offers no answers is held to be the one "
            + "he put off, and the daemon is asked nothing of it",
            JSON.stringify([WantsLeft.isLeft(left, "A", anew.A), asks(left, anew, {})])
                === JSON.stringify([true, none]),
            JSON.stringify([WantsLeft.isLeft(left, "A", anew.A), asks(left, anew, {})]));
        const quiet = [asks(left, held, named),
            asks(left, { A: Object.assign({}, anew.A, { wants: "approval" }) }, {}),
            asks(left, {}, named), asks({}, stands, named)];
        expect("one the daemon says is put off, one whose session asks something else or "
            + "nothing, and one he didn't put off are asked of nothing, and forgotten",
            quiet.every(each => each === none), JSON.stringify(quiet));
        // What the daemon answers a not-now it won't do was read for
        // nothing, so a row left in alert said nowhere why: it is said
        // in the journal, by its code where that is one
        // (sessions-heard.sh), and one it did says nothing. One it put
        // off without saving, as a daemon from before it kept any for
        // later answers, is said too, so a save kept for an hour alone
        // is read in the journal the hour it happens.
        const answered = answer => Sessions.wantsHeard("live01", "LIVE01 gone-1", answer);
        answered({ error: { code: "not-an-ask", message: "LIVE01 asks something new" } });
        answered({ error: { code: "Words of\nits own" } });
        answered({ putOff: "LIVE01 gone-1", later: true });
        answered({ putOff: "LIVE01 gone-1", forMs: 3600000 });
    }

    // Forgotten, one carried is offered no more, as the daemon says; put
    // off, the last boot's go, as it says too, and those apart stay.
    function forgetting() {
        const asked = agentsAsked;
        const ids = Sessions.toReopen.map(one => one.id).join(" ");
        if (asked.length === 1 && !lastBootAsked && ids === "s-before s-fresh s-given-back "
            + "s-hosted s-far s-ferry s-freed") {
            // Once: a check that comes before the daemon has read the ask
            // below, as one does at each not-now it reads, asks no second.
            lastBootAsked = true;
            expect("forgetting asks the daemon, naming the session",
                asked[0].session === "s-ferried" && asked[0].id.startsWith("ask-"),
                JSON.stringify(asked[0]));
            // Asked before it, on the same socket, so heard by now; a
            // viewer reopened since may have kept another after them.
            const told = placesAsked.slice(0, 2).map(one => Object.keys(one.places ?? {}).sort().join(" "));
            expect("the daemon is told the places kept, the one from before too, then none",
                JSON.stringify(told) === '["s-OTHER2 s-moving",""]', JSON.stringify(placesAsked));
            // Asked before it too: each join made, so one offered for its
            // window shutting is offered no more, and each join that ended
            // badly under a session another machine runs, by its address
            // alone, whatever else the script said.
            const shut = joinsAsked.filter(one => one.ask === "join-shut");
            const made = joinsAsked.filter(one => one.ask === "joined").map(one => one.address);
            expect("only a join cut under a session elsewhere is said to the daemon",
                JSON.stringify(shut.map(one => Object.keys(one).sort().concat([one.address])))
                    === '[["address","ask","id","OUTRCH"],["address","ask","id","FARAWY"]]',
                JSON.stringify(shut));
            expect("and each join made is, the first Go To's first",
                made[0] === "FARAWY" && made.filter((one, at) => made.indexOf(one) === at)
                    .sort().join(" ") === "FARAWY FARDSH FARLST", JSON.stringify(made));
            Sessions.putOffLastBoot();
        } else if (asked.length === 2 && ids === "s-ferry s-freed") {
            expect("Not Now asks the daemon to put the last boot off",
                asked[1].ask === "put-off" && Sessions.lastBoot.length === 0,
                JSON.stringify(asked[1]));
            // Asked before that on the same socket, so heard by now.
            // What the shell asked again by itself names its session in
            // capitals, as the daemon's records do, and what his keys
            // asked names it as the row did: the look beside the
            // question, asked again once the daemon's hour for it was
            // over, whichever of its session's it is; the ask Agents'
            // row held, asked for as it is carried into Later; OUTRCH's
            // look, shown to be an earlier ask he put off raised anew,
            // by the name it stands under, then by seven names more
            // and no eighth, then by its own again as its session came
            // back to it; and none that was only held
            // to be one (LIVE01's question twice, OUTRCH's look after
            // an entry with no whole and after one with its whole and
            // no sum, STOOD9's question); then the
            // question asked again as the daemon's records moved, and
            // no second for their moving twice.
            const byItself = one => one.split(" ")[0] === one.split(" ")[1];
            const again = notNowAsked.filter(byItself);
            expect("the shell asks the daemon to put off again each ask he put off, and "
                + "one shown to stand for one, and none it only holds to",
                JSON.stringify(again) === JSON.stringify(["LIVE01 LIVE01 approval-2",
                    "LIVE01 LIVE01 blocked-7", "OUTRCH OUTRCH approval-1"]
                    .concat([11, 12, 13, 14, 15, 16, 17]
                    .map(at => `OUTRCH OUTRCH approval-${at}`), ["OUTRCH OUTRCH approval-1",
                    "LIVE01 LIVE01 question-1"]))
                    && Sessions.wantsAgain["LIVE01 question-1"] === "LIVE01",
                JSON.stringify([notNowAsked, Sessions.wantsAgain]));
            // And each ask his keys put off was asked of the daemon as it
            // was put off: the look, then the question in its place, the
            // look and the question each by itself, the question he saved
            // and then cleared from Later, saved again as his u took the
            // clearing back, his own two, and OUTRCH's look twice, the
            // second with its whole held back.
            const pressed = notNowAsked.filter(one => !byItself(one));
            expect("each ask his keys put off is asked of the daemon, by its own name",
                JSON.stringify(pressed) === JSON.stringify(["live01 LIVE01 approval-2",
                    "live01 LIVE01 question-1", "live01 LIVE01 approval-2",
                    "live01 LIVE01 question-1", "live01 LIVE01 question-8",
                    "live01 LIVE01 question-8", "live01 LIVE01 question-1",
                    "live01 LIVE01 question-0", "outrch OUTRCH approval-1",
                    "outrch OUTRCH approval-1"]),
                JSON.stringify(notNowAsked));
            // An ask he cleared is asked for the daemon's hour alone,
            // never to be saved: at his key by its own name, then by
            // itself once the daemon's hour for it is over and for the
            // one raised anew that stands for it. One
            // carried in from Agents' row is saved, so asked for as any
            // saved is. His u asks its hold back, as bringing one back
            // from Later does, and so does a clear of one he saved, its
            // hour asked only by itself after; his u on that asks the
            // hour back and saves it again.
            expect("each ask he brought back, or cleared and took back, is asked back of the "
                + "daemon, by its own name, and only an ask he cleared is asked put off for "
                + "an hour alone, at his key and by itself for what stands for it",
                JSON.stringify([backAsked, hourAsked]) === JSON.stringify([
                    ["live01 LIVE01 approval-7", "live01 LIVE01 approval-8",
                        "live01 LIVE01 blocked-7", "live01 LIVE01 blocked-8",
                        "live01 LIVE01 question-8", "live01 LIVE01 blocked-8",
                        "live01 LIVE01 question-8", "live01 LIVE01 question-8"],
                    ["live01 LIVE01 blocked-5", "LIVE01 LIVE01 blocked-5",
                        "LIVE01 LIVE01 blocked-6", "live01 LIVE01 blocked-7",
                        "live01 LIVE01 blocked-8", "live01 LIVE01 question-8",
                        "live01 LIVE01 blocked-8", "LIVE01 LIVE01 question-8"]]),
                JSON.stringify([backAsked, hourAsked]));
            // The clearing was told as the machine's own line and never
            // as one of his, once though it was looked for twice, and
            // to no session listed no more.
            const clearsTold = root.steers
                .filter(one => one.ask.steer?.text === "He cleared it.")
                .map(one => [one.ask.address, one.ask.steer?.from]);
            expect("a clearing is told to its session once, as the machine's line and none "
                + "of his",
                JSON.stringify(clearsTold) === JSON.stringify([["LIVE01", "machine"]]),
                JSON.stringify(clearsTold));
            notNowHeard = notNowAsked.length;
            // And his answer to what an unheard session asked, asked of
            // the daemon once and answered as kept (unheardAsksAreHis).
            expect("his answer to what an unheard session asked is asked kept of the daemon, "
                + "and what it answers is given back",
                JSON.stringify(answersAsked.map(one => [one.ask, one.address, one.want,
                    one.value])) === '[["answer","MOVED1","question@2026-12-15T12:00:00.000Z",'
                    + '"north"]]' && JSON.stringify(unheardKept) === '["MOVED1"]',
                JSON.stringify([answersAsked, unheardKept]));
            // Had the daemon not been there to hear that, as it isn't
            // while it starts again, the ask is held as asked no longer
            // and nothing asks until the daemon says something: here its
            // answer to an ask of nobody's, which moves no record.
            Sessions.wantsHeard("LIVE01", "LIVE01 question-1", null);
            Sessions.wantsRenew();
            expect("an ask the daemon wasn't there to hear is held as asked no longer, and "
                + "nothing asks it until the daemon speaks",
                JSON.stringify(Sessions.wantsAgain) === "{}" && Sessions.wantsUnheard,
                JSON.stringify([Sessions.wantsAgain, Sessions.wantsUnheard]));
            stage = "unheard";
            Sessions.wantsAsk("nobody", "NOBODY ask");
        }
    }

    // What a session asked while nothing hears that session is his by the
    // daemon's record alone: listed while he hasn't put it off, ringing
    // nothing, and his answer asked kept of the daemon by the session's
    // address and the want it answers. What the daemon heard of it, and
    // what it answered, is read where the last boot is put off, asked
    // after this on the same socket.
    property var unheardKept: []
    function unheardAsksAreHis(bells) {
        const since = "2026-12-15T12:00:00.000Z";
        const moved = { key: "want:agents:MOVED1", kind: "want", address: "MOVED1",
            title: "Moved", asked: "Which way?", wants: "question", said: "Which way?",
            whole: "", withheld: false, since: since, known: "MOVED1 question-1", sum: "aa",
            rings: false, putOff: false, unheard: true, also: [],
            answers: { want: `question@${since}`, own: true, choices: [
                { value: "north", label: "North", description: "", recommended: true }] } };
        const told = one => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [one] }));
        // But one listed for its machine being out of reach, which a session stands
        // behind (outOfReachAskStands).
        const listed = () => Sessions.unheardAsks.filter(one => one.beyondReach !== true)
            .map(one => one.address).join(" ");
        const before = bells();
        const wantingWas = Sessions.wanting.length;
        told(moved);
        expect("what an unheard session asked is listed by its record, among no session's "
            + "and ringing nothing",
            listed() === "MOVED1" && Sessions.wanting.length === wantingWas
                && bells() === before,
            JSON.stringify([listed(), Sessions.wanting.length - wantingWas, bells() - before]));
        told(Object.assign({}, moved, { putOff: true }));
        expect("one the daemon says he put off is listed no more", listed() === "", listed());
        told(moved);
        Sessions.answerUnheard("MOVED1", { want: moved.answers.want, value: "north" },
            answer => root.unheardKept = root.unheardKept.concat([answer?.kept ?? null]));
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [], gone: [moved.key] }));
        expect("and one the daemon serves no longer is gone from the list", listed() === "",
            listed());
    }

    // What a session asks from a machine out of reach stands on his list for as long as
    // the machine is: its session's row for the minute its want rides a redial, and from
    // then a row made of the daemon's record, marked as out of reach, whatever that record
    // reads of its session, so the shell and the daemon need agree on no instant. It is one
    // row at each: its session's alone a second before the minute ends; the record's at its
    // end and ten minutes on; its session's again as its machine comes back. One he could
    // never act on from here, served no answers and joined by no words, is no row for its
    // machine dropping, and is one once the daemon says its session unheard. The journal's
    // list of those left off what waits on him names it only where no row stands. It
    // sounds nothing while its machine is out, and once as that comes back, this one never
    // having rung. Before, it was in no list from the minute's end for as long as its
    // machine was out of reach. Last, its machine is put out
    // of reach again and what the bell keeps put back after, the daemon's record said once
    // more so the lists are made of that, and the cases that follow ring as they did.
    function outOfReachAskStands(bells) {
        const out = find("OUTRCH");
        const markedAt = out.presence.unreachableSince;
        const served = Sessions.wants.OUTRCH;
        const kept = [Sessions.raisings, Sessions.told, Sessions.unrung, Sessions.rung];
        const told = one => Sessions.wantsKind.said(JSON.stringify({ id: "all",
            changed: [one] }));
        const before = bells();
        const rows = () => [
            Sessions.wanting.filter(session => session.address === "OUTRCH").length,
            Sessions.unheardAsks.filter(one => one.address === "OUTRCH")
                .map(one => one.beyondReach === true), bells() - before, Sessions.unreached];
        const at = after => {
            Sessions.redialClock = () => markedAt + after;
            Sessions.redialTick();
            return rows();
        };
        const stood = [at(59000), at(60000), at(660000)];
        told(Object.assign({}, served, { answers: null }));
        stood.push(rows());
        told(Object.assign({}, served, { answers: null, unheard: true, rings: false }));
        stood.push(rows());
        out.reachable = true;
        told(served);
        Sessions.redialTick();
        stood.push(rows());
        out.reachable = false;
        Sessions.redialClock = () => Date.now();
        Sessions.redialTick();
        told(Object.assign({}, served, { rings: false }));
        told(served);
        stood.push([Sessions.stopped.some(session => session.address === "OUTRCH")]);
        Sessions.raisings = kept[0];
        Sessions.told = kept[1];
        Sessions.unrung = kept[2];
        Sessions.rung = kept[3];
        expect("an ask from a machine out of reach is one row at every instant, its session's "
            + "while it rides and once back, its record's said out of reach between, and "
            + "sounds nothing until it is back",
            JSON.stringify(stood) === JSON.stringify([[1, [], 0, "OUTSHW"],
                [0, [true], 0, "OUTSHW"], [0, [true], 0, "OUTSHW"],
                [0, [], 0, "OUTRCH OUTSHW"], [0, [true], 0, "OUTSHW"],
                [1, [], 1, "OUTSHW"], [false]]), JSON.stringify(stood));
    }

    // An ask he answered stays off everything that says it waits on him until its session
    // takes his answer, at its machine's return too. The road is his laptop's of
    // 2026-12-18: what a session asks from a machine out of reach stands as a row of its
    // record; he answers it, the agents daemon keeps his answer and serves no want of the
    // ask from then; the node comes back with that session in reach, joined by its words,
    // its presence asking still for the seconds it takes to read his answer. Read at each
    // of six seconds from the return, it is in none of: those wanting him (For You's rows
    // and count, the launcher's, the tray's number and the bar's, which Now makes of
    // them), those needing him (the margin's pi and the marks on windows), the looks
    // listed out of reach, the rows made of the daemon's records, those the bell rings
    // for, and For You's count itself; and nothing sounds as it is left out. Before, it
    // stood among those wanting and needing him, and in the count, for 4.4 s.
    // Left out by the daemon's own word alone, the ask it says it holds his answer to
    // (`answer-held`: its address and since when it was asked), so never for good: the
    // word gone, as when his answer is let go, the session's ask shows at once, silent
    // until the daemon serves its want, which then rings as any does; an ask raised
    // since, under a newer since, shows at once though the word still names the older;
    // and a word of another session's ask leaves this one's showing. Once its session
    // has read his answer and asks no more, nothing of it is anywhere. A look that only
    // shows him something, listed out of reach by its session, is listed no more while
    // the daemon says it holds his seeing it. An ask he answers in reach is steered at
    // once, so the daemon serves its want on and says the ask held until its session says
    // it read his answer: while it says so the session is in none of those lists, counts
    // or marks either, and at that word's end it shows again with no bell, its want never
    // having left. Last, the session
    // is put out of reach again with its want served and what the bell keeps put back,
    // as the case before leaves them.
    function anAnsweredAskStaysGone(bells) {
        const out = find("OUTRCH");
        const served = Sessions.wants.OUTRCH;
        const asked = out.presence.wants;
        const kept = [Sessions.raisings, Sessions.told, Sessions.unrung, Sessions.rung];
        const wants = one => Sessions.wantsKind.said(JSON.stringify(Object.assign({ id: "all" },
            one)));
        const holds = one => Sessions.heldKind.said(JSON.stringify(Object.assign({ id: "all" },
            one)));
        const held = { key: `answer-held:agents:OUTRCH:approval@${asked.since}`,
            kind: "answer-held", address: "OUTRCH", wants: "approval", since: asked.since,
            sum: served.sum };
        const mine = list => list.filter(one => String(one.address) === "OUTRCH").length;
        const before = bells();
        const backAt = Date.now();
        let second = 0;
        // Each list as it reads a second on, once the clock has turned and what he can do
        // now is said anew, which every list of those that ask reads, so each is made
        // again: a session's reach and what it asks are set here on the session as the
        // lists hold it, which tells nothing, and a list is otherwise as it last read.
        const reads = () => {
            second += 1;
            Sessions.redialClock = () => backAt + second * 1000;
            Sessions.redialTick();
            WaitingOnYou.standing = ({});
            return [mine(Sessions.wanting), mine(Sessions.needing),
                mine(Sessions.shownBeyondReach), mine(Sessions.unheardAsks),
                mine(Sessions.stopped), ForYouHolds.count - counted, bells() - before];
        };
        // For You's count without this ask's one row, which stands as the case begins,
        // once the lists are made of what the case before left.
        let counted = 0;
        reads();
        counted = ForYouHolds.count - 1;
        const row = [0, 0, 0, 1, 0, 1, 0];
        const none = [0, 0, 0, 0, 0, 0, 0];
        const shows = [1, 1, 0, 0, 0, 1, 0];
        const stood = reads();
        expect("an ask from a machine out of reach stands as one row of its record, counted "
            + "once, before he answers it", JSON.stringify(stood) === JSON.stringify(row),
            JSON.stringify(stood));
        // His answer, as the daemon says it kept: no want of the ask, and the ask held.
        wants({ changed: [], gone: [served.key] });
        holds({ changed: [held] });
        const answered = reads();
        // The node is back: its session in reach, joined by its words, asking still.
        out.reachable = true;
        out.attach = "mycelium attach r-out";
        const back = [reads(), reads(), reads(), reads(), reads(), reads()];
        expect("an ask he answered while its machine was out of reach is in no list, count or "
            + "mark, and rings nothing, from his answer through six seconds of its machine "
            + "back with its session asking still",
            JSON.stringify([answered].concat(back))
                === JSON.stringify([none, none, none, none, none, none, none]),
            JSON.stringify([answered].concat(back)));
        // The daemon's word gone, his answer let go: the ask shows at once, and rings once
        // the daemon serves its want again.
        holds({ changed: [], gone: [held.key] });
        const unheld = reads();
        wants({ changed: [served] });
        const servedAgain = reads();
        expect("an ask the daemon holds no answer to is left out no longer, and rings as its "
            + "want is served",
            JSON.stringify([unheld, servedAgain])
                === JSON.stringify([shows, [1, 1, 0, 0, 1, 1, 1]]),
            JSON.stringify([unheld, servedAgain]));
        // In reach his answer is steered at once and kept by nobody: the daemon serves the
        // want on, and says the ask held until its session says it read his answer.
        holds({ changed: [held] });
        const steered = reads();
        holds({ changed: [], gone: [held.key] });
        const read = reads();
        expect("an ask he answered in reach, its want served on, is among none of those "
            + "wanting or needing him and in no count while the daemon says it held, and "
            + "shows again with no bell more once the daemon says so no longer",
            JSON.stringify([steered, read])
                === JSON.stringify([[0, 0, 0, 0, 1, 0, 1], [1, 1, 0, 0, 1, 1, 1]]),
            JSON.stringify([steered, read]));
        // Held again and served no more, its session raises an ask anew, and the daemon's
        // word names another session's ask: each shows.
        wants({ changed: [], gone: [served.key] });
        holds({ changed: [held] });
        const heldAgain = reads();
        out.presence.wants = Object.assign({}, asked, { since: "2099-01-01T00:00:00.000Z" });
        const raisedAnew = reads();
        out.presence.wants = asked;
        holds({ changed: [Object.assign({}, held, { address: "NOBODY" })] });
        const anothers = reads();
        expect("an ask raised since the one he answered, and one the daemon's word doesn't "
            + "name, each show at once",
            JSON.stringify([heldAgain, raisedAnew, anothers])
                === JSON.stringify([[0, 0, 0, 0, 0, 0, 1], [1, 1, 0, 0, 0, 1, 1],
                    [1, 1, 0, 0, 0, 1, 1]]),
            JSON.stringify([heldAgain, raisedAnew, anothers]));
        // Its session reads his answer: it asks no more, and the daemon holds none.
        holds({ changed: [held] });
        out.presence.wants = undefined;
        const taken = reads();
        holds({ changed: [], gone: [held.key] });
        const letGo = reads();
        expect("once its session has read his answer nothing of the ask is anywhere",
            JSON.stringify([taken, letGo])
                === JSON.stringify([[0, 0, 0, 0, 0, 0, 1], [0, 0, 0, 0, 0, 0, 1]]),
            JSON.stringify([taken, letGo]));
        // One that only shows him something, listed out of reach by its session: seen, the
        // daemon keeping that for its session, it is listed no more, and is again once the
        // daemon holds nothing of it.
        const shown = find("OUTSHW");
        const seen = { key: `answer-held:agents:OUTSHW:approval@${shown.presence.wants.since}`,
            kind: "answer-held", address: "OUTSHW", wants: "approval",
            since: shown.presence.wants.since, sum: "00" };
        const listed = () => Sessions.shownBeyondReach
            .filter(one => String(one.address) === "OUTSHW").length;
        const looks = [listed()];
        holds({ changed: [seen] });
        looks.push(listed());
        holds({ changed: [], gone: [seen.key] });
        looks.push(listed());
        expect("a look he saw from a machine out of reach is listed no more while the daemon "
            + "holds that for its session", JSON.stringify(looks) === "[1,0,1]",
            JSON.stringify(looks));
        out.presence.wants = asked;
        out.reachable = false;
        out.attach = null;
        Sessions.redialClock = () => Date.now();
        Sessions.redialTick();
        wants({ changed: [served] });
        WaitingOnYou.standing = ({});
        Sessions.raisings = kept[0];
        Sessions.told = kept[1];
        Sessions.unrung = kept[2];
        Sessions.rung = kept[3];
    }

    // An answer of his that reached nobody is no want: the agents daemon serves it
    // under a kind of its own (`answer-ungiven`, ruled 2026-12-17) that this watch
    // never names, and told one all the same, as a daemon that served it to every
    // watch would, the shell reads nothing of it: no want of its address, nothing
    // standing, nothing unheard, and no bell, though the want it carries under
    // `ask` said it rang. Nor of one made wrongly with that want's fields laid
    // beside its own, which only its kind then tells from a want. So a shell that
    // knows nothing of the record draws and rings nothing for it.
    function anAnswerThatReachedNobodyRingsNothing(bells) {
        const since = "2026-12-15T12:00:00.000Z";
        const ask = { key: "want:agents:UNGIV1", kind: "want", address: "UNGIV1",
            title: "Ended", asked: "Which way?", wants: "question", said: "Which way?",
            whole: "", withheld: false, since: since, known: "UNGIV1 question-1", sum: "aa",
            rings: true, putOff: false, unheard: true, also: [],
            answers: { want: `question@${since}`, own: true, choices: [] } };
        const ruled = { kind: "answer-ungiven",
            key: `answer-ungiven:agents:UNGIV1:question@${since}:1`, address: "UNGIV1",
            ask: ask, answeredAt: 1, answerRefused: "its session ended", letGoAt: 2,
            answerLabel: "North" };
        const laidBeside = Object.assign({}, ask, ruled,
            { key: `answer-ungiven:agents:UNGIV2:question@${since}:1`, address: "UNGIV2" });
        const reads = () => [Object.keys(Sessions.wantRecords).sort().join(" "),
            Object.keys(Sessions.rings).sort().join(" "),
            Object.keys(Sessions.asksStanding).sort().join(" "),
            Sessions.unheardAsks.map(one => one.address).join(" "),
            Object.keys(Sessions.putOff).sort().join(" "),
            Object.keys(Sessions.wants).sort().join(" "),
            Object.keys(Sessions.hushed).sort().join(" "), Sessions.wanting.length, bells()];
        const before = reads();
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [ruled, laidBeside] }));
        expect("an answer that reached nobody, told to the bell's watch, is held by it",
            Sessions.wantsKind.held[ruled.key]?.kind === "answer-ungiven"
                && Sessions.wantsKind.held[laidBeside.key]?.rings === true,
            JSON.stringify(Object.keys(Sessions.wantsKind.held)));
        expect("and is no want to the shell: none of its address, nothing standing or"
            + " unheard, and no bell",
            JSON.stringify(reads()) === JSON.stringify(before),
            JSON.stringify([before, reads()]));
        Sessions.wantsKind.said(JSON.stringify({ id: "all", changed: [],
            gone: [ruled.key, laidBeside.key] }));
    }

    // The daemon's next words have the ask it didn't hear asked again.
    function unheard() {
        if (notNowAsked.length < notNowHeard + 2)
            return;
        expect("the daemon speaking again is asked what it wasn't there to hear, once",
            JSON.stringify(notNowAsked.slice(notNowHeard)) === JSON.stringify(["nobody NOBODY ask",
                "LIVE01 LIVE01 question-1"]) && !Sessions.wantsUnheard
                && Sessions.wantsAgain["LIVE01 question-1"] === "LIVE01",
            JSON.stringify([notNowAsked, Sessions.wantsAgain, Sessions.wantsUnheard]));
        Sessions.wantsLeave({});
        stage = "forgotten";
        tell({ gone: ["session:s-LIVE01"] });
    }

    // One the node says is gone goes.
    function forgotten() {
        if (addresses() !== "FARAWY NOWIN6 OTHER2 OUTRCH OUTSHW")
            return;
        // The daemon's records moved again while the ask he put off stood,
        // and by now it has heard whatever each move asked of it; and with
        // that ask let go since, what was asked of the daemon is forgotten,
        // so the next he puts off there is asked of it anew.
        expect("the daemon's records moving again asks nothing more of an ask asked again, "
            + "and one let go is held as asked no longer",
            notNowAsked.length === notNowHeard + 2
                && JSON.stringify(Sessions.wantsAgain) === "{}",
            JSON.stringify([notNowAsked, Sessions.wantsAgain]));
        // Told only that it's working now, it keeps the rest of what the
        // node said of it: running here, now in kitty 600's first window,
        // which nothing named.
        // Its terminal is read shut, so the node tells a new digest.
        // Heard as an opening listens, as the next case reads.
        stage = "differing";
        Hearing.listen(true);
        tell({
            changed: [{
                key: "session:s-NOWIN6",
                told: "0000000000000001",
                presence: { session: "s-NOWIN6", addresses: ["NOWIN6"], busy: true,
                    terminal: root.terminal("unix:@kitty-600", "1") }
            }]
        });
    }

    function differing() {
        const unseen = find("NOWIN6");
        if (!unseen || !unseen.presence.busy || !unseen.window)
            return;
        // "hearing a line from mycelium/work" led the longest stall of 5
        // of Joel's 7 openings on 2026-12-08, 14 to 65 ms, and named
        // neither which of the shell's connections to the node heard it
        // nor any part of what it ran. Several lines are heard while
        // this listens, so each name is counted once. Two readers of the
        // session list say their own part by name, so a stall says which
        // of them held it where "sessions' telling" said them together:
        // 45 ms of one turn in his opening of 18:13:12, 16 Dec 2026. For You's holding
        // is the shell's own here, which reads those wanting and says its two parts so.
        const by = " a line from mycelium/harbour for sessions";
        const noted = Hearing.listen(false).map(span => span.name)
            .filter(name => name.endsWith(by)).map(name => name.slice(0, -by.length));
        expect("a session's line heard as an opening listens says whose it was, its sorting,"
            + " and what Sessions did with it in two parts, its rows and those wanting named",
            noted.filter((name, at) => noted.indexOf(name) === at).join(", ")
                === "parsing, comparing, sorting, sessions' reliving after,"
                    + " sessions' rows after, sessions' wanting after,"
                    + " For You's holding after, For You's beside after,"
                    + " sessions' telling after, hearing", JSON.stringify(noted));
        expect("a change saying only what differs keeps the rest", unseen.here
            && JSON.stringify(unseen.kitty) === '{"socket":"unix:@kitty-600","window":1}',
            JSON.stringify(unseen));
        // A window opened with no app id, as every one was before the shell
        // named them, is found by kitty's list: its first is niri's first.
        expect("of a kitty's several windows, one unnamed by kitty's own list",
            unseen.window.id === 20, unseen.window.id);
        // Then it rests, as a session's own work moves it, its window
        // the same: a turn between working and listening moves what the
        // node tells of it, so the change carries a new digest
        // (PiSource.js).
        stage = "resting";
        retoldBefore = Object.assign({}, retold);
        stirredFrom = { running: Sessions.running, wanting: Sessions.wanting,
            live: Sessions.live, row: unseen, working: Sessions.working };
        tell({
            changed: [{
                key: "session:s-NOWIN6",
                told: "0000000000000003",
                presence: { session: "s-NOWIN6", addresses: ["NOWIN6"], busy: false,
                    step: "read", usage: { turns: 4 },
                    terminal: root.terminal("unix:@kitty-600", "1") }
            }]
        });
    }
    // The lists and NOWIN6's row as they stood before it turned to listen.
    property var stirredFrom: null

    // Only a running session moved, so what reads the parked and the
    // closed isn't told they did.
    function resting() {
        if (find("NOWIN6")?.presence.busy !== false)
            return;
        // It watches only what moves a session's `told`, and never asks
        // again for the rest, which nothing of the shell's shows.
        expect("its watch asks only for what the shell reads, and is asked once",
            whens.length === 1 && JSON.stringify(whens[0]) === '["told"]' && !rewatched,
            `${JSON.stringify(whens)}, asked again under its id: ${rewatched}`);
        // Its turn moved its step and what it used beside, which no reader
        // of the lists reads: about as many of the node's changes as every
        // other together, each of which had run every reader of the lists
        // over every session, 8 to 28 ms of one turn in Joel's openings of
        // 17 and 18 Dec 2026. So no list is made again: its row is handed
        // what its presence says now, and only the count working moves.
        const turned = find("NOWIN6");
        expect("a session turning to listen makes no list of sessions again",
            Sessions.running === stirredFrom.running && Sessions.live === stirredFrom.live
                && Sessions.wanting === stirredFrom.wanting && turned === stirredFrom.row,
            `running ${Sessions.running === stirredFrom.running ? "kept" : "made again"}, `
            + `live ${Sessions.live === stirredFrom.live ? "kept" : "made again"}, wanting `
            + `${Sessions.wanting === stirredFrom.wanting ? "kept" : "made again"}, its row `
            + `${turned === stirredFrom.row ? "kept" : "made again"}`);
        expect("its row and who's present are handed what its presence says now",
            turned.presence.step === "read" && turned.presence.usage?.turns === 4
                && Sessions.present.NOWIN6 === turned.presence
                && Sessions.live.some(record => record.presence === turned.presence),
            JSON.stringify([turned.presence, Sessions.present.NOWIN6]));
        expect("and the count of those working is made again",
            Sessions.working === stirredFrom.working - 1,
            `${stirredFrom.working} working before, ${Sessions.working} after`);
        expect("a running session moving alone tells no parked or closed one",
            retold.parked === retoldBefore.parked && retold.closed === retoldBefore.closed,
            `parked told ${retold.parked - retoldBefore.parked}, closed `
            + `${retold.closed - retoldBefore.closed}`);
        // niri opening OTHER2's window anew, by the app id its record names,
        // is told by the windows daemon, and the session's window follows.
        const windows = Niri.windows;
        delete windows["21"];
        windows["23"] = { id: 23, pid: 600, title: "\u03c0 - Lighthouse", opened: "pi-session.7" };
        windowsTell({ changed: [windowRecord(23, 600, "pi-session.7")], gone: ["window:21"] });
        expect("a window opened anew by its app id is its session's once niri says so",
            find("OTHER2")?.window?.id === 23, JSON.stringify(find("OTHER2")?.window));
        // Any program names its own app id, so one opened as what every
        // object inherits is indexed as any other, and the windows after it
        // still are.
        windowsTell({ changed: [windowRecord(77, 610, "constructor")] });
        const inheritedApp = Sessions.niriWindows.opened.constructor;
        expect("a window opened as constructor is indexed by its app id",
            Array.isArray(inheritedApp) && inheritedApp.length === 1 && inheritedApp[0].id === 77,
            String(inheritedApp));
        windowsTell({ changed: [], gone: ["window:77"] });
        expect("and is let go when it goes", !("constructor" in Sessions.niriWindows.opened),
            Object.keys(Sessions.niriWindows.opened).join(" "));
        // A window used is told with when, and the one used last goes
        // first where they're shown or picked, while the focus moving,
        // as it does while the launcher is shut, makes nothing again: no
        // windows by process, no sessions running.
        const inUse = () => Sessions.inUse(Sessions.running).map(session => session.address);
        const before = () => inUse().indexOf("NOWIN6") < inUse().indexOf("OTHER2");
        const nowin = find("NOWIN6").window;
        const made = root.windowsMade;
        const running = Sessions.running;
        windowsTell({ changed: [Object.assign({}, nowin, { order: 200000 }),
            windowRecord(23, 600, "pi-session.7", { order: 300000 })] });
        expect("the session whose window was used last goes first", !before(),
            inUse().join(" "));
        windowsTell({ changed: [Object.assign({}, nowin, { order: 400000 })] });
        expect("and the other once its window is used", before(), inUse().join(" "));
        expect("the focus moving makes nothing again",
            root.windowsMade === made && Sessions.running === running,
            `windows made ${root.windowsMade - made} times, running `
            + `${Sessions.running === running ? "kept" : "made again"}`);
        // A window retitled, or the keys leaving it, makes nothing again.
        windowsTell({ changed: [Object.assign({}, nowin, { order: 400000, title: "renamed",
            focused: false })] });
        expect("a window retitled makes no session's window again", root.windowsMade === made,
            `made ${root.windowsMade - made} times`);
        // A session's step moving alone, which a node that holds none
        // back still sends, is heard and sorted into nothing; the change
        // after it, moving what the node tells of one, is taken.
        sortsBefore = Object.assign({}, PiSource.sorts);
        tell({ changed: [{ key: "session:s-NOWIN6", step: "edit",
            presence: Object.assign({}, find("NOWIN6").presence, { step: "edit" }) }] });
        stage = "ended";
        tell({ changed: [{ key: "session:s-OTHER2", state: "ended", standing: "closed",
            told: "0000000000000002" }] });
    }
    property var sortsBefore: null

    // One the node says has ended goes, though its record stays.
    function ended() {
        if (addresses() !== "FARAWY NOWIN6 OUTRCH OUTSHW")
            return;
        const sorts = [PiSource.sorts.heard - sortsBefore.heard,
            PiSource.sorts.taken - sortsBefore.taken];
        expect("a change moving only a session's step is heard and not taken, the next is",
            sorts[0] === 2 && sorts[1] === 1, `heard ${sorts[0]}, taken ${sorts[1]}`);
        expect("and the one passed over is placed anew by the change taken after it",
            find("NOWIN6").presence.step === "edit", JSON.stringify(find("NOWIN6").presence));
        // A window here joins the one elsewhere, as the node says once its
        // join is up: niri's, opened as pi-session.7. And the node names
        // a window of another's that niri lists none of, as it may for
        // the moment after a join is cut.
        stage = "shut";
        shutBefore = joinsAsked.length;
        tell({ changed: [{ key: "session:r-far", told: "0000000000000004", window: {
            terminal: "kitty", id: "2", within: "unix:@kitty-600", app_id: "pi-session.7" } },
        { key: "session:r-shw", told: "0000000000000005", window: {
            terminal: "kitty", id: "3", within: "unix:@kitty-600", app_id: "pi-session.8" } }] });
    }
    property int shutBefore: 0
    // Whether the daemon standing in offers one whose join was cut, and
    // lets it go once joined, as the agents daemon does.
    property bool joinsTold: false

    // A join that ended badly while another window here is still on its
    // session offers nothing: he has it. Nor does one that ended as no
    // way lost ends it: refused, released, or stopped by his own key,
    // nor by a code past a signal's. The window's own join ending as a
    // way lost does, by ssh's code or its host's, and one ended from
    // outside, by a signal's code or a panic's, though niri still lists
    // it for the moment it takes to close. The daemon then offers it
    // (cut).
    function shut() {
        const far = find("FARAWY");
        if (!far?.window || !find("OUTSHW")?.kitty)
            return;
        expect("the node's window of a join is niri's by its app id",
            far.window.opened === "pi-session.7", JSON.stringify(far.window));
        expect("and one niri lists none of is the node's word alone",
            !find("OUTSHW").window, JSON.stringify(find("OUTSHW").window));
        // The script is answered whether the shell knew a session there:
        // where it ended as a way lost ends one and none is known, as a
        // shell just started knows none, it's `unknown`, and told again.
        const answered = [["NOBODY", "255"], ["NOBODY", "69"], ["NOBODY", "137"],
            ["NOBODY", "1"], ["NOBODY", "130"], ["FARAWY", "255"], ["FARAWY", "143"]]
            .map(one => Sessions.joinEnded(one[0], one[1], "pi-session.9"));
        expect("a join cut where no machine is known to run a session is answered unknown,"
            + " one ended by a signal too, and any other heard",
            JSON.stringify(answered)
                === '["unknown","unknown","unknown","heard","heard","heard","heard"]',
            JSON.stringify(answered));
        for (const code of ["1", "3", "64", "130", "128", "193"])
            Sessions.joinEnded("FARAWY", code, "pi-session.7");
        joinsTold = true;
        // As many asks as codes: what lost() reads after counts them.
        for (const code of ["255", "69", "143", "137", "129", "101"])
            Sessions.joinEnded("FARAWY", code, "pi-session.7");
        stage = "cut";
    }

    // One offered for its window shutting is let go as its join is asked
    // for, and offered again where no window opened for that join, the
    // give-up heard twice as the script's fallback sends it. A join the
    // daemon wasn't there to hear is held, its latest word, and said once
    // it speaks. Reopen of one a window here is on says it's joined only
    // where niri lists that window, never on the node's word alone. A
    // join said after all is the last the daemon hears, so what came
    // before it is all that was asked (lost).
    function cut() {
        if (!Sessions.offered.some(one => one.way === "shut"))
            return;
        const far = find("FARAWY");
        Sessions.joined(far, "pi-session.41");
        expect("a join asked of one offered for its window shutting is kept by its window",
            JSON.stringify(Sessions.joinsComing) === '{"pi-session.41":"FARAWY"}',
            JSON.stringify(Sessions.joinsComing));
        // The give-up lets go the patience its join was asked with, so a
        // press on the row offered again joins at once; and a name any
        // plain object answers to is no join's.
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { "lighthouse:FARAWY": Date.now(), "lighthouse:NOWIN6": 1 });
        Sessions.untaken("constructor", String(Date.now()), "none");
        Sessions.untaken("pi-session.41", String(Date.now()), "none");
        Sessions.untaken("pi-session.41", String(Date.now()));
        expect("a join given up is waited for no longer, another's still",
            Sessions.attaching["lighthouse:FARAWY"] === undefined
                && Sessions.attaching["lighthouse:NOWIN6"] === 1,
            JSON.stringify(Sessions.attaching));
        // One Reopen took whose join then ends as no way lost ends one
        // stays taken: refused, it would be refused again.
        Sessions.joined(far, "pi-session.43");
        Sessions.joinEnded("FARAWY", "1", "pi-session.43");
        Sessions.untaken("pi-session.43", String(Date.now()), "none");
        Sessions.joined(find("NOWIN6"), "pi-session.42");
        expect("and kept no longer once it's given up, nor for one not offered so",
            JSON.stringify(Sessions.joinsComing) === "{}", JSON.stringify(Sessions.joinsComing));
        // A word the daemon hears lets go the older one held of its
        // address, which said after it would undo it.
        Sessions.joinHeard("join-shut", "HEARD2", null);
        Sessions.joinHeard("joined", "HEARD2", {});
        Sessions.joinHeard("join-shut", "UNHERD", null);
        Sessions.joinHeard("joined", "UNHERD", null);
        expect("a join the daemon wasn't there to hear is held, the latest word of it",
            JSON.stringify(Sessions.joinsUnheard) === '{"UNHERD":"joined"}',
            JSON.stringify(Sessions.joinsUnheard));
        const entry = address => ({ address: address, machine: "lighthouse", cwd: "",
            attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", address] });
        Sessions.rejoin(entry("OUTSHW"));
        Sessions.rejoin(entry("FARAWY"));
        Sessions.joinSay("joined", "LASTLY");
        // What was kept of FARAWY is made old, and the clock given: the node's falling
        // silent is the last the shell knows of one in reach.
        Sessions.joinedBy.reached = Object.assign({}, Sessions.joinedBy.reached, { FARAWY: 5 });
        Sessions.redialClock = () => root.silentAt;
        stage = "lost";
        node.active = false;
        root.answering.connected = false;
    }

    // A node lost leaves what it said shown, never a moment with none.
    // The join the daemon didn't hear is said as it answers the asks
    // before, so after the last of them: it's given three asks more to
    // come by, each sent as the one before is heard, and then read
    // whether or not it came, so one never said fails by its own name.
    property int nudges: 0
    readonly property real silentAt: 1797190000000
    function lost() {
        expect("a node lost leaves what it said", addresses() === "FARAWY NOWIN6 OUTRCH OUTSHW",
            addresses());
        const all = joinsAsked.slice(shutBefore).map(one => `${one.ask} ${one.address}`);
        const again = all.filter(one => one === "joined UNHERD").length;
        const nudged = all.filter(one => one.startsWith("joined NUDGE")).length;
        const shut = all.filter(one => one !== "joined UNHERD"
            && !one.startsWith("joined NUDGE"));
        if (Sessions.node?.state !== "not answering" || drawnAsked
            || !shut.includes("joined LASTLY"))
            return;
        if (again === 0 && nudged < 3) {
            if (nudged === nudges) {
                nudges += 1;
                Sessions.joinSay("joined", `NUDGE${nudges}`);
            }
            return;
        }
        // Its lists made again with the node silent, as a window's line makes them, keep
        // what was known as the node fell silent: nothing newer was heard.
        const fell = Sessions.joinedBy.reached.FARAWY;
        Sessions.redialClock = () => root.silentAt + 35000;
        Sessions.relive();
        const silent = Sessions.joinedBy.reached.FARAWY;
        Sessions.redialClock = () => Date.now();
        expect("one in reach is known so until its node falls silent, and no later while "
            + "it is", fell === root.silentAt && silent === root.silentAt,
            JSON.stringify([fell, silent, root.silentAt]));
        expect("a join cut says so once, for its own window and not while another is on it, "
            + "one given up is offered again, and only a window niri lists says it's joined",
            JSON.stringify(shut) === JSON.stringify(["join-shut FARAWY", "join-shut FARAWY",
                "join-shut FARAWY", "join-shut FARAWY", "join-shut FARAWY", "join-shut FARAWY",
                "joined FARAWY", "join-shut FARAWY", "joined FARAWY", "joined NOWIN6",
                "joined FARAWY", "joined LASTLY"]), JSON.stringify(shut));
        expect("and the join the daemon didn't hear is said once it speaks, once",
            again === 1 && JSON.stringify(Sessions.joinsUnheard) === "{}",
            JSON.stringify([all, Sessions.joinsUnheard]));
        const odd = steers.map(one => String(one.ask.address))
            .filter(to => ["SARAWY", "SODDLY", ""].includes(to));
        expect("and the node was asked no steer or wake by a name out of an address's shape",
            odd.length === 0, JSON.stringify(odd));
        drawnAsked = true;
        drawn();
        console.log("a session is known by its own record");
        Qt.callLater(() => Qt.exit(0));
    }

    // What the sessions' kitty's unit writes beside its socket, as a case
    // writes it here: its pid, which says which windows it drew.
    FileView {
        id: kittyPidFile
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/pi-sessions/kitty.pid`
        blockWrites: true
    }
    // What a portal writes of the cell its window shows (modules/portal), as
    // a case writes it here: under the address the launcher opened it on,
    // under the pid of a kitty of his own, and under the sessions' kitty's.
    FileView {
        id: shownOnFar
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/portal/shows/FARAWY`
        blockWrites: true
        printErrors: false
    }
    FileView {
        id: shownInKitty
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/portal/shows/kitty-900`
        blockWrites: true
        printErrors: false
    }
    FileView {
        id: shownInOurs
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/portal/shows/kitty-4242`
        blockWrites: true
        printErrors: false
    }
    // And two no portal writes: the name a window with no pid would make,
    // and a file beside the folder, where a name that walks out of it leads.
    FileView {
        id: shownUnnamed
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/portal/shows/kitty-`
        blockWrites: true
        printErrors: false
    }
    FileView {
        id: shownOutside
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/portal/ESCAPE`
        blockWrites: true
        printErrors: false
    }
    property bool drawnAsked: false
    // Any program can give its window a viewer's app id, so once the
    // sessions' kitty's pid is known, as its unit writes it, a window it
    // didn't draw is never taken for a viewer: not raised or focused, not
    // let go of as one come, nor a running session's window. The pid read
    // is kept through a restart, so the case lets it go as it ends, leaving
    // any case after it the app id alone. Each window is heard as niri's
    // signal hears it, but called, so a throw fails the check rather than
    // passing as the signal's warning.
    function drawn() {
        const view = ["mycelium", "--realm", "harbour", "attach", "--host", "harbour-attended",
            "--session", "s-forged"];
        const named = "pi-hosted.s-forged";
        const unforged = Niri.windows;
        const focused = id => JSON.stringify(Niri.acted) === `{"FocusWindow":{"id":${id}}}`;
        // Each said, though one fails, as each holds apart from the others.
        const failed = [];
        const expect = (what, holds, said) => {
            if (!holds)
                failed.push(`${what}: ${said}`);
        };
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        const forged = { id: 88, pid: 880, opened: named };
        Niri.windows = Object.assign({}, unforged, { "88": forged });
        Niri.acted = null;
        const forgedFrom = Niri.spawns.length;
        Sessions.reopen({ id: "s-forged", cwd: "/tmp", hosted: true, view });
        expect("a window another program named as a viewer is never raised as one",
            !focused(88) && Niri.spawns.length === forgedFrom + 1,
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(forgedFrom).join("\n")}`);
        // As Go To asks for its viewer, so the one coming is focused.
        Sessions.goingTo = { app: named, at: Date.now(), from: Sessions.keysAt() };
        Niri.acted = null;
        Sessions.windowHeard(forged);
        expect("nor is it taken for the viewer come, nor focused as Go To's",
            Sessions.viewerComing(named) && Niri.acted === null
            && Sessions.goingTo?.app === named,
            `${JSON.stringify(Sessions.attaching)} ${JSON.stringify(Niri.acted)}`);
        const drawnHere = { id: 89, pid: 4242, opened: named };
        Niri.windows = Object.assign({}, unforged, { "88": forged, "89": drawnHere });
        Sessions.windowHeard(drawnHere);
        expect("while the one the sessions' kitty drew is taken as come, and focused",
            !Sessions.viewerComing(named) && Sessions.goingTo === null && focused(89),
            `${JSON.stringify(Sessions.attaching)} ${JSON.stringify(Niri.acted)}`);
        Niri.acted = null;
        Sessions.reopen({ id: "s-forged", cwd: "/tmp", hosted: true, view });
        expect("and raised as its viewer", focused(89), JSON.stringify(Niri.acted));
        // A running one's window, named by its viewer's app id, is only
        // one the sessions' kitty drew, so Go To raises none another did.
        const hosting = { hosted: true, session: "s-forged" };
        const window = Sessions.windowOf({ presence: hosting }, {}, { [named]: [forged] });
        Niri.windows = Object.assign({}, unforged, { "88": forged });
        Niri.acted = null;
        const goneFrom = Niri.spawns.length;
        const forgedWent = Sessions.goTo({ address: "FORGED", presence: hosting, attach: view,
            window: forged, here: true });
        const goneFor = Niri.spawns.slice(goneFrom);
        expect("nor is it a running session's window, nor raised by Go To",
            window === null && !focused(88), `${JSON.stringify(window)} `
                + JSON.stringify(Niri.acted));
        // Its own viewer is asked for, and whose window holds its name is
        // said, so a pid read wrong, with every viewer refused, is seen at
        // the press.
        expect("Go To opens its own, saying another program's window holds its name",
            forgedWent === true && goneFor.length === 1 && asked(goneFor[0])?.classed === named
            && root.unhosted === "FORGED" && root.unhostedWhy === "unowned",
            `${root.unhosted} ${root.unhostedWhy} ${goneFor.join(" | ")}`);
        // Pressed again while that one comes, it's held back, said opening,
        // which went, since its window is coming.
        const heldWent = Sessions.goTo({ address: "FORGED", presence: hosting, attach: view,
            window: forged, here: true });
        expect("while its own comes, Go To says it's opening, opening no other",
            heldWent === true && Niri.spawns.length === goneFrom + 1
            && root.unhostedWhy === "opening",
            `${root.unhostedWhy} ${Niri.spawns.slice(goneFrom).join(" | ")}`);
        // The window that comes for it is refused too, as a pid read wrong
        // refuses its own: Go To asks for none again, now or once its
        // patience runs out, and says why, rather than opening another
        // viewer of the same session with every press.
        const cameRefused = { id: 93, pid: 880, opened: named };
        Niri.windows = Object.assign({}, unforged, { "88": forged, "93": cameRefused });
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.windowHeard(cameRefused);
        expect("the press waiting on it is told its own came refused",
            root.unhosted === "FORGED" && root.unhostedWhy === "disowned",
            `${root.unhosted} ${root.unhostedWhy}`);
        expect("and is told only once", !(named in Sessions.pressedFor),
            JSON.stringify(Object.keys(Sessions.pressedFor)));
        // Nor is it still taken as coming, so a press once that window
        // closes asks afresh, rather than saying opening of nothing.
        expect("nor is its viewer still taken as coming", !Sessions.viewerComing(named),
            JSON.stringify(Sessions.attaching[named] ?? null));
        root.unhostedWhy = "";
        const disownedWent = Sessions.goTo({ address: "FORGED", presence: hosting,
            attach: view, window: forged, here: true });
        expect("one whose own came refused is asked for no more, said so",
            disownedWent === false && Niri.spawns.length === goneFrom + 1
            && root.unhostedWhy === "disowned",
            `${root.unhostedWhy} ${Niri.spawns.slice(goneFrom).join(" | ")}`);
        // Nor by a wake, which keeps where it slept for the press that can
        // open it once that window closes.
        const sleptForged = { address: "FORGED", here: true, window: null, kitty: null,
            attach: view, presence: { hosted: true, session: "s-forged", state: "parked" } };
        const keptBeforeWake = Sessions.keptPlaces;
        Sessions.keepPlaces(Object.assign({}, keptBeforeWake, { "s-forged": { workspace: 5,
            column: 2, at: 0, slept: true, asleep: true } }));
        root.unhostedWhy = "";
        Sessions.wake(sleptForged);
        expect("nor by a wake, said so, keeping where it slept",
            Niri.spawns.length === goneFrom + 1 && root.unhostedWhy === "disowned"
            && Sessions.keptPlaces["s-forged"]?.slept === true,
            `${root.unhostedWhy} ${JSON.stringify(Sessions.keptPlaces["s-forged"] ?? null)}`);
        // Nor by the walk's wake, which says nothing, being no press, and
        // keeps where it slept too.
        root.unhostedWhy = "";
        Sessions.wakeReopened(sleptForged, { one: { id: "s-forged" }, at: null, told: "" });
        expect("nor by the walk's wake, unsaid, keeping where it slept",
            Niri.spawns.length === goneFrom + 1 && root.unhostedWhy === ""
            && Sessions.keptPlaces["s-forged"]?.slept === true,
            `${root.unhostedWhy} ${JSON.stringify(Sessions.keptPlaces["s-forged"] ?? null)}`);
        Sessions.keepPlaces(keptBeforeWake);
        // The walk's wake (wakeReopened) is no press: with its viewer
        // already coming it says nothing and takes no focus, as a handover
        // wakes it with Joel nowhere near.
        const walkWords = view.slice(0, -1).concat(["s-walk-woken"]);
        const walkWoken = { address: "WALKWOKEN", here: true, window: null, kitty: null,
            attach: walkWords, presence: { hosted: true, session: "s-walk-woken",
                state: "parked" } };
        // Marked coming rather than asked for, so it spawns nothing the
        // counts below would take for another ask.
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { "pi-hosted.s-walk-woken": Date.now() });
        const keptBeforeWalk = Sessions.keptPlaces;
        Sessions.keepPlaces(Object.assign({}, keptBeforeWalk, { "s-walk-woken": {
            workspace: 5, column: 2, at: 0, slept: true, asleep: true } }));
        const goingBeforeWalk = Sessions.goingTo;
        root.unhosted = "";
        Sessions.wakeReopened(walkWoken, { one: { id: "s-walk-woken" }, at: null, told: "" });
        expect("the walk's wake while its viewer comes says nothing, nor takes the focus",
            root.unhosted === "" && Sessions.goingTo === goingBeforeWalk,
            `${root.unhosted} ${JSON.stringify(Sessions.goingTo)}`);
        Sessions.goingTo = goingBeforeWalk;
        Sessions.keepPlaces(keptBeforeWalk);
        Sessions.forgetAsk("pi-hosted.s-walk-woken");
        // Nor by a row's Reopen, nor by the shell's own asks, once its
        // patience has run out, and none of them lets Go To ask again.
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [named]: Date.now() - Sessions.viewPatience - 1 });
        root.unhostedWhy = "";
        Sessions.reopen({ id: "s-forged", cwd: "/tmp", hosted: true, view });
        expect("nor by a row's Reopen, said so",
            Niri.spawns.length === goneFrom + 1 && root.unhostedWhy === "disowned",
            `${root.unhostedWhy} ${Niri.spawns.slice(goneFrom).join(" | ")}`);
        const askedAgain = Sessions.viewWith(view, named, null, "forged");
        root.unhostedWhy = "";
        Sessions.goTo({ address: "FORGED", presence: hosting, attach: view, window: forged,
            here: true });
        expect("nor by the shell's own asks, after which Go To still asks none",
            !askedAgain && Niri.spawns.length === goneFrom + 1
            && root.unhostedWhy === "disowned",
            `${askedAgain} ${root.unhostedWhy} ${Niri.spawns.slice(goneFrom).join(" | ")}`);
        // Once the window that came for it closes, a stray listed before
        // the ask holds the name alone: the refusal goes with the window it
        // was of, so Go To opens its own again, saying why, rather than
        // saying disowned of a window that came for no ask.
        Niri.windows = Object.assign({}, unforged, { "88": forged });
        root.unhostedWhy = "";
        Sessions.goTo({ address: "FORGED", presence: hosting, attach: view, window: forged,
            here: true });
        expect("once the window that came closes, Go To opens its own again, said so",
            Niri.spawns.length === goneFrom + 2 && root.unhostedWhy === "unowned",
            `${root.unhostedWhy} ${Niri.spawns.slice(goneFrom).join(" | ")}`);
        // No kitty took the ask whose window came refused, so that window
        // was another program's, not its own drawn by a pid read wrong: the
        // refusal goes, and Go To opens its own beside it, saying why,
        // rather than holding it unopenable while that window stays. A
        // give-up older than the ask is another's and leaves it.
        const untook = "pi-hosted.s-untook";
        const untookWords = view.slice(0, -1).concat(["s-untook"]);
        const untookSession = { address: "UNTOOK", presence: { hosted: true,
            session: "s-untook" }, attach: untookWords, here: true };
        Sessions.viewWith(untookWords, untook, null, "untook", { address: "UNTOOKFIRST" });
        const untookAsked = Number(Sessions.attaching[untook]);
        const untookStray = { id: 102, pid: 880, opened: untook };
        Niri.windows = Object.assign({}, unforged, { "102": untookStray });
        Sessions.windowHeard(untookStray);
        const refusedBefore = Sessions.refusedOwn(untook);
        // A press meanwhile, said disowned, takes the focus its own would;
        // once no kitty took the ask, it's told so, and that focus is let
        // go, as nothing it asked for comes.
        const goingBeforeUntook = Sessions.goingTo;
        // What the press is told opens the launcher to say it, so where
        // his keys were is read ahead of the telling: that launcher is
        // taken since the press, not there at it.
        const layersBeforeUntook = Sessions.layersTaken;
        root.atUnhosted = () => Sessions.layerTook("the launcher");
        Sessions.goTo(untookSession);
        root.atUnhosted = null;
        Sessions.layerLeft("the launcher");
        const untookPressFrom = Sessions.goingTo?.from?.layers;
        const untookPressTook = Sessions.goingTo?.app === untook;
        // A give-up none of the ask's ends no refusal, nor lets the press's
        // focus go, nor tells it anything.
        const untookHeld = () => Sessions.refusedOwn(untook) && Sessions.goingTo?.app === untook
            && untook in Sessions.disownedSaid && root.unhostedWhy === "disowned";
        Sessions.untaken(untook, String(untookAsked - 1));
        const keptOnOlder = untookHeld();
        // A time from when the script can no longer answer for that ask is
        // none of its give-ups either.
        Sessions.untaken(untook, String(untookAsked + Sessions.answerPatience));
        const keptOnLast = untookHeld();
        Sessions.untaken(untook, String(untookAsked + Sessions.answerPatience + 1));
        const keptOnLater = untookHeld();
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.untaken(untook, String(untookAsked));
        const untookTold = `${root.unhosted} ${root.unhostedWhy}`;
        const untookLetGo = Sessions.goingTo?.app !== untook;
        expect("a give-up timed past the script's answer ends no refusal, nor touches the press",
            keptOnLast && keptOnLater, `${keptOnLast} ${keptOnLater} `
                + `${JSON.stringify(Sessions.refusedAsks)} ${JSON.stringify(Sessions.goingTo)}`);
        expect("a press told disowned keeps where his keys were ahead of its telling",
            untookPressFrom === layersBeforeUntook, `${untookPressFrom} ${layersBeforeUntook}`);
        expect("a press told disowned is told no kitty took it, its focus let go",
            untookPressTook && untookTold === "UNTOOK untaken" && untookLetGo,
            `${untookPressTook} ${untookTold} ${JSON.stringify(Sessions.goingTo)}`);
        const untookFrom = Niri.spawns.length;
        root.unhostedWhy = "";
        Sessions.goTo(untookSession);
        expect("a refusal goes once no kitty took its ask, so Go To opens its own, said so",
            refusedBefore && keptOnOlder && !Sessions.refusedOwn(untook)
            && Niri.spawns.length === untookFrom + 1 && root.unhostedWhy === "unowned",
            `${refusedBefore} ${keptOnOlder} ${root.unhostedWhy} `
                + Niri.spawns.slice(untookFrom).join(" | "));
        Sessions.forgetAsk(untook);
        Sessions.goingTo = goingBeforeUntook;
        Niri.windows = Object.assign({}, unforged, { "88": forged });
        // A viewer Reopen Them All kept a place for, opened there by itself
        // once Joel isn't on it, that no kitty took keeps that place, as it
        // was, so it opens there once a kitty can, rather than wherever
        // niri puts it next, or nowhere.
        const keptNamed = "pi-hosted.s-kept-untaken";
        const keptPlace = { workspace: 5, column: 1, at: Date.now(), asked: true,
            waiting: view.slice(0, -1).concat(["s-kept-untaken"]), named: keptNamed,
            title: "Reef" };
        const keptBeforeUntaken = Sessions.keptPlaces;
        Sessions.keepPlaces({ "s-kept-untaken": keptPlace });
        const keptFrom = Niri.spawns.length;
        const keptSpawns = () => Niri.spawns.slice(keptFrom)
            .filter(command => command.includes(keptNamed)).length;
        Niri.acted = null;
        Sessions.viewKept();
        const keptAsked = keptSpawns() === 1
            && Sessions.keptPlaces["s-kept-untaken"] === undefined;
        const keptAskedAt = JSON.stringify(Niri.acted);
        Sessions.untaken(keptNamed, String(Sessions.attaching[keptNamed]));
        const keptBack = JSON.stringify(Sessions.keptPlaces["s-kept-untaken"]);
        // It's asked for again only once a kitty draws under another pid,
        // as one alive that only didn't answer may yet draw the first ask's
        // window, and one down comes back under a new one.
        Sessions.viewKept();
        const keptHeld = keptSpawns() === 1
            && Sessions.keptPlaces["s-kept-untaken"] !== undefined;
        // Written as a kitty started again writes it, in a folder made
        // anew, which no watch hears, its unit then saying it started
        // (kittyStarted), as niri may say nothing while Joel is away.
        kittyPidFile.setText("4343\n");
        Niri.acted = null;
        Sessions.kittyStarted?.();
        const keptAskedAgain = keptSpawns() === 2 && keptAskedAt.includes(keptNamed)
            && JSON.stringify(Niri.acted) === keptAskedAt;
        expect("a kept viewer no kitty took keeps its place as it was, under the kitty's pid",
            keptAsked
            && keptBack === JSON.stringify(Object.assign({}, keptPlace, { keptUnder: "4242" })),
            `${keptAsked} ${keptBack}`);
        expect("and is asked there again only once a kitty draws under another pid",
            keptHeld && keptAskedAgain,
            `${keptHeld} ${keptSpawns()} ${keptAskedAt} ${JSON.stringify(Niri.acted)}`);
        // Given up on again, its place is let go, so a kitty that stays down
        // isn't asked for it again with every move of niri's.
        Sessions.untaken(keptNamed, String(Sessions.attaching[keptNamed]));
        const keptLetGo = Sessions.keptPlaces["s-kept-untaken"] === undefined;
        kittyPidFile.setText("4444\n");
        Sessions.readKittyPid();
        Sessions.viewKept();
        expect("given up on again, its place is let go, and it's asked for no more",
            keptLetGo && keptSpawns() === 2,
            `${JSON.stringify(Sessions.keptPlaces["s-kept-untaken"])} ${keptSpawns()}`);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Sessions.forgetAsk(keptNamed);
        // A kitty down as it's asked, its pid file gone with its folder,
        // keeps the place under the pid last read, held while the file
        // says none, and asked for again once a kitty writes another.
        const keptOne = (id, marks) => Object.assign({}, keptPlace,
            { waiting: view.slice(0, -1).concat([id]), named: `pi-hosted.${id}` }, marks ?? {});
        const spawnsOf = (named, from) => Niri.spawns.slice(from)
            .filter(command => command.includes(named)).length;
        // The pid a place was kept under, kept still or asked for since.
        const keptUnderOf = id => Sessions.keptPlaces[id]?.keptUnder
            ?? Sessions.keptAsks[`pi-hosted.${id}`]?.place?.keptUnder;
        // Who was told what since untell, and how many times, as a press
        // told twice in one give-up would flash its foot: named apart from
        // the root's told(id), which reads what a boot told a session.
        const untell = () => {
            root.unhosted = "";
            root.unhostedWhy = "";
            root.unhostedTold = 0;
        };
        const heard = () => `${root.unhosted} ${root.unhostedWhy} x${root.unhostedTold}`;
        const downNamed = "pi-hosted.s-kept-down";
        Sessions.keepPlaces({ "s-kept-down": keptOne("s-kept-down") });
        const downFrom = Niri.spawns.length;
        kittyPidFile.setText("\n");
        Sessions.viewKept();
        Sessions.untaken(downNamed, String(Sessions.attaching[downNamed]));
        const downUnder = Sessions.keptPlaces["s-kept-down"]?.keptUnder;
        Sessions.viewKept();
        const downHeld = spawnsOf(downNamed, downFrom) === 1;
        kittyPidFile.setText("5353\n");
        Sessions.kittyStarted?.();
        expect("a kitty down as it's asked keeps the place under the pid last read, held so",
            downUnder === "4242" && downHeld, `${downUnder} ${spawnsOf(downNamed, downFrom)}`);
        expect("and a kitty come back, as its unit says it started, is asked for it",
            spawnsOf(downNamed, downFrom) === 2, String(spawnsOf(downNamed, downFrom)));
        Sessions.untaken(downNamed, String(Sessions.attaching[downNamed]));
        Sessions.forgetAsk(downNamed);
        // A kitty started again while the script waited, its pid read
        // before the give-up is heard, as its unit says it started first,
        // isn't the one the ask went to: the place is kept under the pid
        // asked, and the new kitty asked as it's kept, as nothing else
        // would ask while niri is quiet.
        const lateNamed = "pi-hosted.s-kept-late";
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Sessions.keepPlaces({ "s-kept-late": keptOne("s-kept-late") });
        const lateFrom = Niri.spawns.length;
        Sessions.viewKept();
        kittyPidFile.setText("6363\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(lateNamed, String(Sessions.attaching[lateNamed]));
        const lateUnder = keptUnderOf("s-kept-late");
        expect("a kitty started again before the give-up is heard is asked, as not the one asked",
            lateUnder === "4242" && spawnsOf(lateNamed, lateFrom) === 2 && heard() === "  x0",
            `${lateUnder} ${spawnsOf(lateNamed, lateFrom)} ${heard()}`);
        Sessions.untaken(lateNamed, String(Sessions.attaching[lateNamed]));
        Sessions.forgetAsk(lateNamed);
        // A kitty down as it's asked, come back while the script waits up
        // to 20 s for its socket, is the one the script asks: kept under it,
        // it isn't asked again at once, as it may yet draw the first ask's
        // window, which a second ask would open another beside.
        const backNamed = "pi-hosted.s-kept-back";
        Sessions.keepPlaces({ "s-kept-back": keptOne("s-kept-back") });
        const backFrom = Niri.spawns.length;
        kittyPidFile.setText("\n");
        Sessions.viewKept();
        kittyPidFile.setText("5454\n");
        Sessions.kittyStarted?.();
        Sessions.untaken(backNamed, String(Sessions.attaching[backNamed]));
        const backUnder = keptUnderOf("s-kept-back");
        expect("a kitty come back while the script waited is taken as asked, not asked again",
            backUnder === "5454" && spawnsOf(backNamed, backFrom) === 1,
            `${backUnder} ${spawnsOf(backNamed, backFrom)}`);
        Sessions.forgetAsk(backNamed);
        // A kitty the shell didn't hear start, as when the unit's word is
        // missed, asked by the pid its file says, isn't taken for another
        // at the give-up: the file is read again, not the pid last heard.
        const staleNamed = "pi-hosted.s-kept-stale";
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Sessions.keepPlaces({ "s-kept-stale": keptOne("s-kept-stale") });
        const staleFrom = Niri.spawns.length;
        kittyPidFile.setText("6565\n");
        Sessions.viewKept();
        Sessions.untaken(staleNamed, String(Sessions.attaching[staleNamed]));
        const staleUnder = keptUnderOf("s-kept-stale");
        expect("a kitty the shell didn't hear start, asked, isn't asked again at the give-up",
            staleUnder === "6565" && spawnsOf(staleNamed, staleFrom) === 1,
            `${staleUnder} ${spawnsOf(staleNamed, staleFrom)}`);
        Sessions.forgetAsk(staleNamed);
        // A press holding the ask (heldBack), asked again of a kitty come
        // since, is told its viewer was asked for again and keeps its own
        // focus, as its viewer is on its way, rather than told that ask is
        // over, or that it wasn't asked again.
        const pressedNamed = "pi-hosted.s-kept-pressed";
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Sessions.keepPlaces({ "s-kept-pressed": keptOne("s-kept-pressed") });
        const pressedFrom = Niri.spawns.length;
        Sessions.viewKept();
        const goingBeforePressed = Sessions.goingTo;
        Sessions.goTo({ address: "PRESSED",
            presence: { hosted: true, session: "s-kept-pressed" },
            attach: keptOne("s-kept-pressed").waiting, here: true });
        const pressedGoing = Sessions.goingTo;
        kittyPidFile.setText("6666\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(pressedNamed, String(Sessions.attaching[pressedNamed]));
        expect("a press asked again of a kitty come since is told so, its own focus kept",
            spawnsOf(pressedNamed, pressedFrom) === 2 && heard() === "PRESSED askedAgain x1"
            && pressedGoing?.app === pressedNamed && Sessions.goingTo === pressedGoing
            && Sessions.pressedFor[pressedNamed]?.address === "PRESSED",
            `${spawnsOf(pressedNamed, pressedFrom)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        // Given up on again, under the kitty come since, it's asked no
        // more: its press is told untaken and the focus it took let go, so
        // the foot doesn't stay on asked again.
        untell();
        Sessions.untaken(pressedNamed, String(Sessions.attaching[pressedNamed]));
        expect("a press asked again and given up on again is told untaken, its focus let go",
            heard() === "PRESSED untaken x1" && Sessions.goingTo === null
            && spawnsOf(pressedNamed, pressedFrom) === 2,
            `${heard()} ${JSON.stringify(Sessions.goingTo)} `
                + `${spawnsOf(pressedNamed, pressedFrom)}`);
        Sessions.goingTo = goingBeforePressed;
        Sessions.forgetAsk(pressedNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A press whose focus another Go To took before its give-up is told
        // it was asked for again, and keeps the ask, so its next give-up
        // tells it untaken; neither touches that other press's focus.
        const elsewhereNamed = "pi-hosted.s-kept-elsewhere";
        Sessions.keepPlaces({ "s-kept-elsewhere": keptOne("s-kept-elsewhere") });
        const elsewhereFrom = Niri.spawns.length;
        Sessions.viewKept();
        const goingBeforeElsewhere = Sessions.goingTo;
        Sessions.goTo({ address: "ELSEWHERE",
            presence: { hosted: true, session: "s-kept-elsewhere" },
            attach: keptOne("s-kept-elsewhere").waiting, here: true });
        const otherGoing = { app: "pi-hosted.s-kept-other", at: Date.now(),
            from: Sessions.keysAt() };
        Sessions.goingTo = otherGoing;
        kittyPidFile.setText("6969\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(elsewhereNamed, String(Sessions.attaching[elsewhereNamed]));
        expect("a press asked again after another took the focus leaves that focus be",
            spawnsOf(elsewhereNamed, elsewhereFrom) === 2
            && heard() === "ELSEWHERE askedAgain x1" && Sessions.goingTo === otherGoing
            && Sessions.pressedFor[elsewhereNamed]?.address === "ELSEWHERE",
            `${spawnsOf(elsewhereNamed, elsewhereFrom)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        untell();
        Sessions.untaken(elsewhereNamed, String(Sessions.attaching[elsewhereNamed]));
        expect("a press asked again, its focus taken, given up on again, is told untaken",
            heard() === "ELSEWHERE untaken x1" && Sessions.goingTo === otherGoing,
            `${heard()} ${JSON.stringify(Sessions.goingTo)}`);
        Sessions.goingTo = goingBeforeElsewhere;
        Sessions.forgetAsk(elsewhereNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A press asked again whose viewer then comes is told it came, so a
        // launcher shut meanwhile doesn't open on asked again about a viewer
        // already up (tellOnOpen); a start's as started. One come past the
        // script's answer is left untold, as one come after a stray is.
        const cameNamed = "pi-hosted.s-kept-came";
        Sessions.keepPlaces({ "s-kept-came": keptOne("s-kept-came") });
        Sessions.viewKept();
        const goingBeforeCame = Sessions.goingTo;
        Sessions.goTo({ address: "CAME", presence: { hosted: true, session: "s-kept-came" },
            attach: keptOne("s-kept-came").waiting, here: true });
        kittyPidFile.setText("7070\n");
        Sessions.readKittyPid();
        Sessions.untaken(cameNamed, String(Sessions.attaching[cameNamed]));
        untell();
        Niri.acted = null;
        Sessions.windowHeard({ id: 116, pid: 7070, opened: cameNamed });
        expect("a press asked again whose viewer comes is told it came, the viewer focused",
            heard() === "CAME cameAgain x1" && focused(116) && !(cameNamed in Sessions.pressedFor),
            `${heard()} ${JSON.stringify(Niri.acted)}`);
        Sessions.goingTo = goingBeforeCame;
        Sessions.forgetAsk(cameNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        const cameHeld = "pi-hosted.s-kept-came-started";
        Sessions.keepPlaces({ "s-kept-came-started": keptOne("s-kept-came-started") });
        Sessions.viewKept();
        const goingBeforeCameHeld = Sessions.goingTo;
        Sessions.viewStarted("harbour-attended", "s-kept-came-started", cameHeld, "Reef", "/tmp",
            { address: "CAMEHELD" });
        kittyPidFile.setText("7171\n");
        Sessions.readKittyPid();
        Sessions.untaken(cameHeld, String(Sessions.attaching[cameHeld]));
        untell();
        Sessions.windowHeard({ id: 117, pid: 7171, opened: cameHeld });
        expect("a start asked again whose viewer comes is told it came as started",
            heard() === "CAMEHELD startedCameAgain x1", heard());
        Sessions.goingTo = goingBeforeCameHeld;
        Sessions.forgetAsk(cameHeld);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        const cameLate = "pi-hosted.s-kept-came-late";
        Sessions.keepPlaces({ "s-kept-came-late": keptOne("s-kept-came-late") });
        Sessions.viewKept();
        const goingBeforeCameLate = Sessions.goingTo;
        Sessions.goTo({ address: "CAMELATE",
            presence: { hosted: true, session: "s-kept-came-late" },
            attach: keptOne("s-kept-came-late").waiting, here: true });
        kittyPidFile.setText("7272\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(cameLate, String(Sessions.attaching[cameLate]));
        const lateTold = heard();
        if ("askedAgainAt" in Sessions)
            Sessions.askedAgainAt = Object.assign({}, Sessions.askedAgainAt,
                { [cameLate]: Date.now() - Sessions.answerPatience - 1000 });
        untell();
        Sessions.windowHeard({ id: 118, pid: 7272, opened: cameLate });
        expect("a press asked again whose viewer comes past the script's answer is left untold",
            lateTold === "CAMELATE askedAgain x1" && heard() === "  x0", `${lateTold} ${heard()}`);
        Sessions.goingTo = goingBeforeCameLate;
        Sessions.forgetAsk(cameLate);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A re-ask whose window came refused is over: a fresh press once that
        // window closes asks afresh, so its viewer coming isn't said to have
        // come when asked for once more.
        const cameFresh = "pi-hosted.s-kept-came-fresh";
        Sessions.keepPlaces({ "s-kept-came-fresh": keptOne("s-kept-came-fresh") });
        Sessions.viewKept();
        const goingBeforeCameFresh = Sessions.goingTo;
        const cameFreshRow = { address: "CAMEFRESH",
            presence: { hosted: true, session: "s-kept-came-fresh" },
            attach: keptOne("s-kept-came-fresh").waiting, here: true };
        Sessions.goTo(cameFreshRow);
        kittyPidFile.setText("7474\n");
        Sessions.readKittyPid();
        Sessions.untaken(cameFresh, String(Sessions.attaching[cameFresh]));
        const cameFreshStray = { id: 120, pid: 880, opened: cameFresh };
        const listedBeforeCameFresh = Niri.windows;
        Niri.windows = Object.assign({}, listedBeforeCameFresh, { "120": cameFreshStray });
        untell();
        Sessions.windowHeard(cameFreshStray);
        const cameFreshRefused = heard();
        Niri.windows = listedBeforeCameFresh;
        Sessions.goTo(Object.assign({}, cameFreshRow, { address: "CAMEFRESHTOO" }));
        const cameFreshAsked = Sessions.pressedFor[cameFresh]?.address;
        untell();
        Sessions.windowHeard({ id: 121, pid: 7474, opened: cameFresh });
        expect("a fresh press after a re-ask came refused isn't told its viewer came again",
            cameFreshRefused === "CAMEFRESH disowned x1" && cameFreshAsked === "CAMEFRESHTOO"
            && heard() === "  x0", `${cameFreshRefused} ${cameFreshAsked} ${heard()}`);
        Sessions.goingTo = goingBeforeCameFresh;
        Sessions.forgetAsk(cameFresh);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A press told disowned, as the walk's viewer came refused, is told
        // it was asked for again, as a held-back press is, once the refusal
        // ends with no kitty taking the ask and it's asked again of a kitty
        // come since (refusedUntaken), its own focus kept.
        const disownedNamed = "pi-hosted.s-kept-disowned";
        Sessions.keepPlaces({ "s-kept-disowned": keptOne("s-kept-disowned") });
        const disownedFrom = Niri.spawns.length;
        Sessions.viewKept();
        const disownedStray = { id: 114, pid: 880, opened: disownedNamed };
        const listedBeforeDisowned = Niri.windows;
        Niri.windows = Object.assign({}, listedBeforeDisowned, { "114": disownedStray });
        Sessions.windowHeard(disownedStray);
        const goingBeforeKeptDisowned = Sessions.goingTo;
        root.unhostedWhy = "";
        Sessions.goTo({ address: "DISOWNED",
            presence: { hosted: true, session: "s-kept-disowned" },
            attach: keptOne("s-kept-disowned").waiting, here: true });
        const disownedGoing = Sessions.goingTo;
        const disownedTold = root.unhostedWhy;
        kittyPidFile.setText("6767\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(disownedNamed, String(Sessions.refusedAt[disownedNamed]));
        expect("a press told disowned, asked again of a kitty come since, is told so, focus kept",
            disownedTold === "disowned" && spawnsOf(disownedNamed, disownedFrom) === 2
            && heard() === "DISOWNED askedAgain x1"
            && disownedGoing?.app === disownedNamed && Sessions.goingTo === disownedGoing
            && Sessions.pressedFor[disownedNamed]?.address === "DISOWNED",
            `${disownedTold} ${spawnsOf(disownedNamed, disownedFrom)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        Niri.windows = listedBeforeDisowned;
        untell();
        Sessions.untaken(disownedNamed, String(Sessions.attaching[disownedNamed]));
        expect("a press told disowned, asked again, given up on again, is told untaken",
            heard() === "DISOWNED untaken x1" && Sessions.goingTo === null
            && spawnsOf(disownedNamed, disownedFrom) === 2,
            `${heard()} ${JSON.stringify(Sessions.goingTo)} `
                + `${spawnsOf(disownedNamed, disownedFrom)}`);
        Sessions.goingTo = goingBeforeKeptDisowned;
        Sessions.forgetAsk(disownedNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A start told startedDisowned, as the walk's viewer came refused,
        // is told it was asked for again as started once the refusal ends
        // and it's asked again of a kitty come since, its own focus kept.
        const disownedStarted = "pi-hosted.s-kept-disowned-started";
        Sessions.keepPlaces({ "s-kept-disowned-started": keptOne("s-kept-disowned-started") });
        const disownedStartedFrom = Niri.spawns.length;
        Sessions.viewKept();
        const disownedStartedStray = { id: 122, pid: 880, opened: disownedStarted };
        const listedBeforeDisownedStarted = Niri.windows;
        Niri.windows = Object.assign({}, listedBeforeDisownedStarted,
            { "122": disownedStartedStray });
        Sessions.windowHeard(disownedStartedStray);
        const goingBeforeDisownedStarted = Sessions.goingTo;
        root.unhostedWhy = "";
        Sessions.viewStarted("harbour-attended", "s-kept-disowned-started", disownedStarted,
            "Reef", "/tmp", { address: "STARTEDDISOWNED" });
        const disownedStartedGoing = Sessions.goingTo;
        const disownedStartedTold = root.unhostedWhy;
        kittyPidFile.setText("7575\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(disownedStarted, String(Sessions.refusedAt[disownedStarted]));
        expect("a start told disowned, asked again of a kitty come since, is told so as started",
            disownedStartedTold === "startedDisowned"
            && spawnsOf(disownedStarted, disownedStartedFrom) === 2
            && heard() === "STARTEDDISOWNED startedAskedAgain x1"
            && disownedStartedGoing?.app === disownedStarted
            && Sessions.goingTo === disownedStartedGoing
            && Sessions.pressedFor[disownedStarted]?.startedInHost === true,
            `${disownedStartedTold} ${spawnsOf(disownedStarted, disownedStartedFrom)} `
                + `${heard()} ${JSON.stringify(Sessions.goingTo)}`);
        Niri.windows = listedBeforeDisownedStarted;
        Sessions.goingTo = goingBeforeDisownedStarted;
        Sessions.forgetAsk(disownedStarted);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // A start held back as the walk's viewer comes, asked again of a
        // kitty come since, is told so as started, its own focus kept.
        const heldNamed = "pi-hosted.s-kept-started";
        Sessions.keepPlaces({ "s-kept-started": keptOne("s-kept-started") });
        const heldFrom = Niri.spawns.length;
        Sessions.viewKept();
        const goingBeforeStarted = Sessions.goingTo;
        root.unhostedWhy = "";
        Sessions.viewStarted("harbour-attended", "s-kept-started", heldNamed, "Reef", "/tmp",
            { address: "STARTED" });
        const startedGoing = Sessions.goingTo;
        const startedTold = root.unhostedWhy;
        kittyPidFile.setText("6868\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(heldNamed, String(Sessions.attaching[heldNamed]));
        expect("a start held back, asked again of a kitty come since, is told so as started",
            startedTold === "startedOpening" && spawnsOf(heldNamed, heldFrom) === 2
            && heard() === "STARTED startedAskedAgain x1"
            && startedGoing?.app === heldNamed && Sessions.goingTo === startedGoing
            && Sessions.pressedFor[heldNamed]?.address === "STARTED"
            && Sessions.pressedFor[heldNamed]?.startedInHost === true,
            `${startedTold} ${spawnsOf(heldNamed, heldFrom)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        untell();
        Sessions.untaken(heldNamed, String(Sessions.attaching[heldNamed]));
        expect("a start asked again and given up on again is told so as started, focus let go",
            heard() === "STARTED startedUntaken x1" && Sessions.goingTo === null
            && spawnsOf(heldNamed, heldFrom) === 2,
            `${heard()} ${JSON.stringify(Sessions.goingTo)} ${spawnsOf(heldNamed, heldFrom)}`);
        Sessions.goingTo = goingBeforeStarted;
        Sessions.forgetAsk(heldNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // With no kitty's pid ever read, a kitty come again can't be told
        // from the one given up on, so the place is let go, not held unasked.
        const unknownNamed = "pi-hosted.s-kept-unknown";
        kittyPidFile.setText("\n");
        Sessions.kittyPidRead = "";
        Sessions.keepPlaces({ "s-kept-unknown": keptOne("s-kept-unknown") });
        Sessions.viewKept();
        const unknownAsked = unknownNamed in Sessions.keptAsks;
        Sessions.untaken(unknownNamed, String(Sessions.attaching[unknownNamed]));
        const unknownLeft = JSON.stringify(Sessions.keptPlaces["s-kept-unknown"]);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("with no kitty's pid known, a kept viewer no kitty took has its place let go",
            unknownAsked && unknownLeft === undefined, `${unknownAsked} ${unknownLeft}`);
        Sessions.forgetAsk(unknownNamed);
        // A press since the walk's ask, its window come refused and closed,
        // asks afresh; no kitty taking that, the walk's place isn't kept
        // again, as only the walk's own ask let it go, and the press is
        // told, its focus let go.
        const freshNamed = "pi-hosted.s-kept-fresh";
        const freshWords = view.slice(0, -1).concat(["s-kept-fresh"]);
        Sessions.keepPlaces({ "s-kept-fresh":
            Object.assign({}, keptPlace, { waiting: freshWords, named: freshNamed }) });
        Sessions.viewKept();
        const freshKeptAsk = freshNamed in Sessions.keptAsks;
        const freshStray = { id: 109, pid: 880, opened: freshNamed };
        const listedBeforeFresh = Niri.windows;
        Niri.windows = Object.assign({}, listedBeforeFresh, { "109": freshStray });
        Sessions.windowHeard(freshStray);
        Niri.windows = listedBeforeFresh;
        Sessions.viewWith(freshWords, freshNamed, null, "Reef", { address: "FRESHASK" });
        const goingBeforeFresh = Sessions.goingTo;
        // Joel's Go To while that ask comes takes it over, focus and all
        // (heldBack).
        Sessions.goTo({ address: "FRESH", presence: { hosted: true, session: "s-kept-fresh" },
            attach: freshWords, here: true });
        const freshTook = Sessions.goingTo?.app === freshNamed;
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.untaken(freshNamed, String(Sessions.attaching[freshNamed]));
        expect("a press since the walk's ask, no kitty taking it, keeps no walk's place, told so",
            freshKeptAsk && freshTook && Sessions.keptPlaces["s-kept-fresh"] === undefined
            && `${root.unhosted} ${root.unhostedWhy}` === "FRESH untaken"
            && Sessions.goingTo === null,
            `${freshKeptAsk} ${JSON.stringify(Sessions.keptPlaces["s-kept-fresh"])} `
                + `${root.unhosted} ${root.unhostedWhy} ${JSON.stringify(Sessions.goingTo)}`);
        Sessions.goingTo = goingBeforeFresh;
        Sessions.forgetAsk(freshNamed);
        // A walk's viewer whose window came refused, no kitty taking its ask,
        // keeps the walk's place as one no window came for does, under the
        // kitty's pid, as the refusal ends (refusedUntaken).
        const refusedKept = "pi-hosted.s-kept-refused";
        const refusedKeptPlace = Object.assign({}, keptPlace,
            { waiting: view.slice(0, -1).concat(["s-kept-refused"]), named: refusedKept });
        Sessions.keepPlaces({ "s-kept-refused": refusedKeptPlace });
        Sessions.viewKept();
        const refusedKeptAsk = refusedKept in Sessions.keptAsks;
        const refusedKeptStray = { id: 110, pid: 880, opened: refusedKept };
        const listedBeforeRefusedKept = Niri.windows;
        Niri.windows = Object.assign({}, listedBeforeRefusedKept, { "110": refusedKeptStray });
        Sessions.windowHeard(refusedKeptStray);
        const refusedKeptAt = Sessions.refusedAt[refusedKept];
        untell();
        Sessions.untaken(refusedKept, String(refusedKeptAt));
        const refusedKeptBack = JSON.stringify(Sessions.keptPlaces["s-kept-refused"]);
        expect("a walk's viewer come refused, no kitty taking it, keeps the walk's place",
            refusedKeptAsk && refusedKeptAt !== undefined && !Sessions.refusedOwn(refusedKept)
            && refusedKeptBack
                === JSON.stringify(Object.assign({}, refusedKeptPlace, { keptUnder: "4242" }))
            && heard() === "  x0",
            `${refusedKeptAsk} ${refusedKeptAt} ${refusedKeptBack} ${heard()}`);
        Niri.windows = listedBeforeRefusedKept;
        Sessions.forgetAsk(refusedKept);
        // Its kitty come since, a walk's viewer come refused is asked again
        // as the refusal ends, and with no press told disowned, nobody is
        // told (refusedUntaken).
        const refusedAgain = "pi-hosted.s-kept-refused-again";
        Sessions.keepPlaces({ "s-kept-refused-again": keptOne("s-kept-refused-again") });
        const refusedAgainFrom = Niri.spawns.length;
        Sessions.viewKept();
        const refusedAgainStray = { id: 119, pid: 880, opened: refusedAgain };
        Niri.windows = Object.assign({}, listedBeforeRefusedKept, { "119": refusedAgainStray });
        Sessions.windowHeard(refusedAgainStray);
        kittyPidFile.setText("7373\n");
        Sessions.readKittyPid();
        untell();
        Sessions.untaken(refusedAgain, String(Sessions.refusedAt[refusedAgain]));
        expect("a walk's viewer come refused, asked again of a kitty come since, tells nobody",
            spawnsOf(refusedAgain, refusedAgainFrom) === 2 && heard() === "  x0",
            `${spawnsOf(refusedAgain, refusedAgainFrom)} ${heard()}`);
        Niri.windows = listedBeforeRefusedKept;
        Sessions.forgetAsk(refusedAgain);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Sessions.keepPlaces(keptBeforeUntaken);
        // A stray come for an ask while its press waits is said disowned at
        // once, as a pid read wrong is likelier. A press again meanwhile is
        // said so too, but takes the focus its own would; and its own come
        // after, the stray still listed, is focused and said come, so the
        // foot doesn't keep saying it isn't viewed.
        const cameAfter = "pi-hosted.s-came-after";
        const cameAfterWords = view.slice(0, -1).concat(["s-came-after"]);
        const cameAfterRow = { address: "CAMEAFTER", here: true, attach: cameAfterWords,
            presence: { hosted: true, session: "s-came-after" }, window: null };
        const listedBeforeAfter = Niri.windows;
        const goingBeforeAfter = Sessions.goingTo;
        Sessions.viewWith(cameAfterWords, cameAfter, null, "Reef", { address: "FIRSTPRESS" });
        const strayFirst = { id: 104, pid: 880, opened: cameAfter };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "104": strayFirst });
        root.unhostedWhy = "";
        Sessions.windowHeard(strayFirst);
        const saidFirst = `${root.unhosted} ${root.unhostedWhy}`;
        Sessions.goingTo = null;
        root.unhostedWhy = "";
        Sessions.goTo(cameAfterRow);
        const saidAgain = `${root.unhosted} ${root.unhostedWhy}`;
        const tookFocus = Sessions.goingTo?.app === cameAfter;
        const ownAfter = { id: 105, pid: 4242, opened: cameAfter };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "104": strayFirst, "105": ownAfter });
        Niri.acted = null;
        root.unhostedWhy = "";
        Sessions.windowHeard(ownAfter);
        expect("a stray come for an ask is said disowned at once",
            saidFirst === "FIRSTPRESS disowned", saidFirst);
        expect("a press again meanwhile is said disowned, taking the focus its own would",
            saidAgain === "CAMEAFTER disowned" && tookFocus, `${saidAgain} ${tookFocus}`);
        expect("its own come after is focused, and said come after the stray",
            focused(105) && root.unhosted === "CAMEAFTER" && root.unhostedWhy === "cameAfter",
            `${JSON.stringify(Niri.acted)} ${root.unhosted} ${root.unhostedWhy}`);
        Sessions.forgetAsk(cameAfter);
        Sessions.goingTo = goingBeforeAfter;
        Niri.windows = listedBeforeAfter;
        // The window refused for an ask, seen as the kitty's once its pid is
        // read again, is said viewed as its own after all, not as one come
        // after another, as no other came.
        const ownAll = "pi-hosted.s-own-after-all";
        Sessions.viewWith(view.slice(0, -1).concat(["s-own-after-all"]), ownAll, null, "Reef",
            { address: "OWNALL" });
        const misread = { id: 106, pid: 880, opened: ownAll };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "106": misread });
        Sessions.windowHeard(misread);
        kittyPidFile.setText("880\n");
        Sessions.readKittyPid();
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.windowHeard(misread);
        const ownAllSaid = `${root.unhosted} ${root.unhostedWhy}`;
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("the window refused, seen as its own once the pid is read again, is said so",
            ownAllSaid === "OWNALL ownAfterAll", ownAllSaid);
        Sessions.forgetAsk(ownAll);
        Niri.windows = listedBeforeAfter;
        // And so as Go To raises it, its pid read first, though niri says
        // nothing of it changing: the press told disowned is told then.
        const ownRaised = "pi-hosted.s-own-raised";
        const ownRaisedWords = view.slice(0, -1).concat(["s-own-raised"]);
        Sessions.viewWith(ownRaisedWords, ownRaised, null, "Reef", { address: "OWNRAISED" });
        const misreadRaised = { id: 111, pid: 880, opened: ownRaised };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "111": misreadRaised });
        Sessions.windowHeard(misreadRaised);
        // A press meanwhile is told disowned and takes the focus its own
        // would; raised, its own focused by the press that raised it, that
        // focus is let go, or a retitle would take Joel back to it.
        const goingBeforeRaised = Sessions.goingTo;
        Sessions.goingTo = null;
        const raisedRow = { presence: { hosted: true, session: "s-own-raised" },
            attach: ownRaisedWords, here: true };
        Sessions.goTo(Object.assign({ address: "RAISEDFIRST" }, raisedRow));
        const raisedTookFocus = Sessions.goingTo?.app === ownRaised;
        kittyPidFile.setText("880\n");
        root.unhosted = "";
        root.unhostedWhy = "";
        Niri.acted = null;
        Sessions.goTo(Object.assign({ address: "RAISER" }, raisedRow));
        const ownRaisedSaid = `${root.unhosted} ${root.unhostedWhy}`;
        const raisedFocused = focused(111);
        const raisedLetGo = Sessions.goingTo === null;
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("the window refused, raised by Go To once its pid is read again, is said so then",
            raisedFocused && ownRaisedSaid === "RAISEDFIRST ownAfterAll",
            `${raisedFocused} ${ownRaisedSaid}`);
        expect("and the focus a press told disowned took is let go as it's raised",
            raisedTookFocus && raisedLetGo,
            `${raisedTookFocus} ${JSON.stringify(Sessions.goingTo)}`);
        Sessions.goingTo = goingBeforeRaised;
        Sessions.forgetAsk(ownRaised);
        Niri.windows = listedBeforeAfter;
        // And as a row's Reopen raises it, waiting for its host
        // (reopenWaiting), as Go To does.
        const ownWaiting = "pi-hosted.s-own-waiting";
        Sessions.viewWith(view.slice(0, -1).concat(["s-own-waiting"]), ownWaiting, null,
            "Reef", { address: "OWNWAITING" });
        const misreadWaiting = { id: 113, pid: 880, opened: ownWaiting };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "113": misreadWaiting });
        Sessions.windowHeard(misreadWaiting);
        kittyPidFile.setText("880\n");
        root.unhosted = "";
        root.unhostedWhy = "";
        Niri.acted = null;
        Sessions.reopenWaiting({ id: "s-own-waiting" });
        const ownWaitingSaid = `${root.unhosted} ${root.unhostedWhy}`;
        const waitingFocused = focused(113);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("and so as a row's Reopen raises it, waiting for its host",
            waitingFocused && ownWaitingSaid === "OWNWAITING ownAfterAll",
            `${waitingFocused} ${ownWaitingSaid}`);
        Sessions.forgetAsk(ownWaiting);
        Niri.windows = listedBeforeAfter;
        // A press whose ask came refused long ago, its window seen as the
        // kitty's only now, isn't told: the script long done with that ask,
        // its words would meet Joel's next open of the launcher, whatever
        // he opens it for.
        const ownStale = "pi-hosted.s-own-stale";
        Sessions.viewWith(view.slice(0, -1).concat(["s-own-stale"]), ownStale, null, "Reef",
            { address: "OWNSTALE" });
        const misreadStale = { id: 112, pid: 880, opened: ownStale };
        Niri.windows = Object.assign({}, listedBeforeAfter, { "112": misreadStale });
        Sessions.windowHeard(misreadStale);
        Sessions.refusedAt = Object.assign({}, Sessions.refusedAt,
            { [ownStale]: Date.now() - Sessions.answerPatience - 1 });
        kittyPidFile.setText("880\n");
        Sessions.readKittyPid();
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.windowHeard(misreadStale);
        const ownStaleSaid = `${root.unhosted} ${root.unhostedWhy}`;
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a press refused past the script's answer isn't told its window was its own",
            ownStaleSaid === " ", ownStaleSaid);
        Sessions.forgetAsk(ownStale);
        Niri.windows = listedBeforeAfter;
        // A stray come long after an ask that never came isn't taken for
        // that ask's own refused, so Go To would open its own beside it.
        const stale = "pi-hosted.s-stale";
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [stale]: Date.now() - Sessions.viewPatience - 1 });
        const lateStray = { id: 94, pid: 880, opened: stale };
        Niri.windows = Object.assign({}, unforged, { "94": lateStray });
        Sessions.windowHeard(lateStray);
        expect("a stray come after its ask's patience is no ask's own refused",
            !(stale in Sessions.refusedAsks), JSON.stringify(Sessions.refusedAsks));
        Niri.windows = Object.assign({}, unforged, { "88": forged, "93": cameRefused });
        const unstale = Object.assign({}, Sessions.attaching);
        delete unstale[stale];
        Sessions.attaching = unstale;
        // A press held back over the shell's own ask takes it over, so a
        // give-up is said to it; one the shell made by itself tells no one.
        const heldWords = view.slice(0, -1).concat(["s-held"]);
        Sessions.viewWith(heldWords, "pi-hosted.s-held", null, "held");
        Sessions.goTo({ address: "HELD", presence: { hosted: true, session: "s-held" },
            attach: heldWords, here: true });
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.untaken("pi-hosted.s-held", String(Date.now()));
        expect("a press held back is told when none took the window it waited on",
            root.unhosted === "HELD" && root.unhostedWhy === "untaken",
            `${root.unhosted} ${root.unhostedWhy}`);
        const byItself = { address: "BYITSELF", presence: { hosted: true, session: "s-own" },
            attach: view.slice(0, -1).concat(["s-own"]), here: true };
        const askedByItself = Sessions.view(byItself, null);
        root.unhosted = "";
        Sessions.untaken("pi-hosted.s-own", String(Date.now()));
        expect("while one the shell asked for by itself is told to no one",
            askedByItself && root.unhosted === "" && !Sessions.viewerComing("pi-hosted.s-own"),
            `${askedByItself} ${root.unhosted}`);
        // A stray niri listed before its viewer was asked for, first heard
        // as it changes while that ask stands, is no ask's own refused.
        const before = "pi-hosted.s-before";
        const listedStray = { id: 95, pid: 880, opened: before };
        Niri.windows = Object.assign({}, unforged,
            { "88": forged, "93": cameRefused, "95": listedStray });
        const askedBefore = Sessions.viewWith(view.slice(0, -1).concat(["s-before"]), before,
            null, "before");
        Sessions.windowHeard(listedStray);
        expect("a stray listed before its ask is no ask's own refused as it changes",
            askedBefore && !(before in Sessions.refusedAsks),
            `${askedBefore} ${JSON.stringify(Sessions.refusedAsks)}`);
        Sessions.forgetAsk(before);
        // Nor does Reopen Them All's walk take a stray for the viewer it
        // waits on, whose kept place would go to it.
        const walked = { id: 96, pid: 880, opened: "pi-hosted.s-walked" };
        Niri.windows = Object.assign({}, unforged, { "88": forged, "93": cameRefused,
            "96": walked });
        const waitedOn = { id: "s-walked", classed: walked.opened, opened: null };
        Sessions.reopening = { waiting: waitedOn, late: [] };
        Sessions.reopenedWindow(96);
        Sessions.reopening = null;
        expect("nor is one the walk waits on", waitedOn.opened === null,
            JSON.stringify(waitedOn));
        // Its viewer come refused, or taken by no kitty, the walk waits on
        // it no more, as none can come for that ask, rather than for its
        // patience, viewer after viewer; it goes on at its pace, keeping it
        // neither late nor begun, so the walk can end and a press asks for
        // it again once its window closes, and the refused window is no
        // late one's either.
        const refusedWalk = { id: 97, pid: 880, session: true,
            opened: "pi-hosted.s-refused-walk" };
        const waitedRefused = { id: "s-refused-walk", classed: refusedWalk.opened, opened: null };
        const walkNext = { one: { id: "s-walk-next", cwd: "/tmp", hosted: true }, at: null };
        Sessions.reopening = { waiting: waitedRefused, late: [], queue: [walkNext], placed: [],
            behind: [], begun: ["s-refused-walk"], looking: null, settling: false, back: null,
            focused: false };
        Sessions.reopenStartedAt = Date.now();
        Sessions.viewWith(view.slice(0, -1).concat(["s-refused-walk"]), refusedWalk.opened,
            null, "walk");
        Niri.windows = Object.assign({}, unforged, { "88": forged, "93": cameRefused,
            "97": refusedWalk });
        Sessions.windowHeard(refusedWalk);
        const goneOnRefused = Sessions.reopening?.waiting === null
            && Sessions.reopening?.late.includes(waitedRefused) === false
            && waitedRefused.opened === null
            && Sessions.reopening?.begun.includes("s-refused-walk") === false;
        const paced = Sessions.reopening?.queue.length === 1;
        const untakenWalk = "pi-hosted.s-untaken-walk";
        const waitedUntaken = { id: "s-untaken-walk", classed: untakenWalk, opened: null };
        Sessions.reopenStartedAt = 0;
        if (Sessions.reopening) {
            Sessions.reopening.waiting = waitedUntaken;
            Sessions.reopening.queue = [walkNext];
            Sessions.reopening.begun = ["s-refused-walk", "s-untaken-walk"];
        }
        Sessions.viewWith(view.slice(0, -1).concat(["s-untaken-walk"]), untakenWalk, null,
            "walk");
        Sessions.untaken(untakenWalk, String(Date.now()));
        // None can come once no kitty took it, so it's kept neither late
        // nor begun, and a Reopen Them All pressed again asks for it.
        const goneOnUntaken = Sessions.reopening?.waiting === null
            && Sessions.reopening?.late.includes(waitedUntaken) === false
            && Sessions.reopening?.begun.includes("s-untaken-walk") === false;
        // Begun at once, the pace before it moot, no pace stands to hold
        // the walk's settling (reopenPaced).
        const wentOn = Sessions.reopening?.queue.length === 0 && Sessions.reopenPaced === false;
        Sessions.reopening = null;
        Sessions.forgetAsk(refusedWalk.opened);
        // The script waits a minute for the kitty's answer, past the walk's
        // 30 s patience: one given up on already is late no more once no
        // kitty took it, and the walk, with nothing else left, ends.
        const lateWalk = "pi-hosted.s-late-walk";
        const givenUp = { id: "s-late-walk", classed: lateWalk, opened: null };
        Sessions.reopening = { waiting: null, late: [givenUp], queue: [], placed: [],
            behind: [], begun: ["s-late-walk"], looking: null, settling: false, back: null,
            focused: false };
        Sessions.viewWith(view.slice(0, -1).concat(["s-late-walk"]), lateWalk, null, "walk");
        Sessions.untaken(lateWalk, String(Date.now()));
        const lateLeft = JSON.stringify(Sessions.reopening);
        const endedOnLate = Sessions.reopening === null;
        Sessions.reopening = null;
        Sessions.forgetAsk(lateWalk);
        // A window come refused once the walk's patience gave up on it, as a
        // kitty slow to draw at a cold boot brings it, ends it as one come
        // in time does: it's late no more, and the walk ends.
        const lateRefused = "pi-hosted.s-late-refused";
        const refusedLate = { id: "s-late-refused", classed: lateRefused, opened: null };
        Sessions.reopening = { waiting: null, late: [refusedLate], queue: [], placed: [],
            behind: [], begun: ["s-late-refused"], looking: null, settling: false, back: null,
            focused: false };
        Sessions.viewWith(view.slice(0, -1).concat(["s-late-refused"]), lateRefused, null,
            "walk");
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [lateRefused]: Date.now() - Sessions.viewPatience - 1 });
        const listedBeforeSlow = Niri.windows;
        const slowRefused = { id: 98, pid: 880, opened: lateRefused };
        Niri.windows = Object.assign({}, listedBeforeSlow, { "98": slowRefused });
        Sessions.heardWindow(slowRefused);
        const lateRefusedLeft = JSON.stringify(Sessions.reopening);
        const endedOnLateRefused = Sessions.reopening === null;
        // Taken as its ask's own, it holds off a second ask while listed.
        const lateRefusedHolds = Sessions.refusedOwn(lateRefused)
            && !Sessions.viewerComing(lateRefused);
        Sessions.reopening = null;
        Sessions.forgetAsk(lateRefused);
        Niri.windows = listedBeforeSlow;
        // But only while the script could still answer for its ask: a
        // window of that name come minutes after is a stray, which leaves
        // the walk holding it late and refuses nothing.
        const strayLate = "pi-hosted.s-stray-late";
        const heldLate = { id: "s-stray-late", classed: strayLate, opened: null };
        Sessions.reopening = { waiting: null, late: [heldLate], queue: [], placed: [],
            behind: [], begun: ["s-stray-late"], looking: null, settling: false, back: null,
            focused: false };
        Sessions.viewWith(view.slice(0, -1).concat(["s-stray-late"]), strayLate, null, "walk");
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [strayLate]: Date.now() - 300000 });
        const strayAfter = { id: 100, pid: 880, opened: strayLate };
        Niri.windows = Object.assign({}, listedBeforeSlow, { "100": strayAfter });
        Sessions.heardWindow(strayAfter);
        const strayLeft = JSON.stringify(Sessions.reopening);
        const heldOnStray = Sessions.reopening?.late.includes(heldLate) === true
            && !(strayLate in Sessions.refusedAsks);
        Sessions.reopening = null;
        Sessions.forgetAsk(strayLate);
        Niri.windows = listedBeforeSlow;
        // Nor does the moment between its ask's patience and the walk's,
        // both 30 s, keep one still waited on from being taken as its own.
        const waitedLate = "pi-hosted.s-waited-late";
        const stillWaited = { id: "s-waited-late", classed: waitedLate, opened: null };
        Sessions.reopening = { waiting: stillWaited, late: [], queue: [], placed: [],
            behind: [], begun: ["s-waited-late"], looking: null, settling: false, back: null,
            focused: false };
        Sessions.viewWith(view.slice(0, -1).concat(["s-waited-late"]), waitedLate, null, "walk");
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { [waitedLate]: Date.now() - Sessions.viewPatience - 1 });
        const waitedRefusedLate = { id: 101, pid: 880, opened: waitedLate };
        Niri.windows = Object.assign({}, listedBeforeSlow, { "101": waitedRefusedLate });
        Sessions.heardWindow(waitedRefusedLate);
        const waitedLeft = JSON.stringify(Sessions.reopening);
        const goneOnWaited = Sessions.reopening === null
            || Sessions.reopening.waiting !== stillWaited;
        Sessions.reopening = null;
        Sessions.forgetAsk(waitedLate);
        Niri.windows = listedBeforeSlow;
        // Beside another still late, or behind the lock, where the walk is
        // settled once the lock lets go (placeBehind), it goes on without
        // it: neither late nor begun, so a press asks for it again. The
        // lock is held (locked) or let go a moment ago, niri not yet given
        // the keys back (lettingGo); either way the lock's end then settles
        // the walk, which ends, as reopenSettling's first round finds
        // nothing to place.
        const lateGoesOn = (named, others, locked, lettingGo) => {
            const given = { id: named.slice("pi-hosted.".length), classed: named, opened: null };
            // One held behind the lock whose window is gone, which only the
            // lock's end lets go (placeBehind), so the walk ending shows it
            // ran.
            const behind = locked || lettingGo ? [{ entry: { id: "s-behind-gone", at: null } }]
                : [];
            Sessions.reopening = { waiting: null, late: [given].concat(others), queue: [],
                placed: [], behind, begun: [given.id].concat(others.map(one => one.id)),
                looking: null, settling: false, back: null, focused: false };
            Sessions.behindTheLock = locked;
            if (lettingGo)
                Sessions.lockLetGo = false;
            Sessions.viewWith(view.slice(0, -1).concat([given.id]), named, null, "walk");
            Sessions.untaken(named, String(Date.now()));
            const going = Sessions.reopening;
            const left = JSON.stringify(going);
            const on = going !== null && going.late.length === others.length
                && !going.begun.includes(given.id)
                && others.every(one => going.late.includes(one) && going.begun.includes(one.id));
            let ends = null;
            let parts = "";
            if (locked || lettingGo) {
                Sessions.behindTheLock = false;
                // No pace stands: the walk's, begun by the cases above, ended
                // as its next was begun (reopenSoon, which the walk's pace
                // case proves), so the lock's end settles the walk itself
                // (placeBehind). Each part is said, so a failure says which.
                const paced = Sessions.reopenPaced === true;
                Sessions.lockGone();
                const letGoBehind = Sessions.reopening?.behind.length === 0;
                const settling = Sessions.reopening?.settling === true;
                Sessions.settleNextReopened();
                const ended = Sessions.reopening === null;
                ends = !paced && letGoBehind && settling && ended;
                parts = JSON.stringify({ paced, letGoBehind, settling, ended });
            }
            // Let go with no walk left for it, and at once, as the cases
            // after it place what they open.
            Sessions.reopening = null;
            Sessions.behindTheLock = false;
            Sessions.lockLetGo = true;
            Sessions.forgetAsk(named);
            return { on, left, ends, parts };
        };
        const stillLate = { id: "s-still-late", classed: "pi-hosted.s-still-late", opened: null };
        const besideLate = lateGoesOn("pi-hosted.s-late-beside", [stillLate], false);
        const lockedLate = lateGoesOn("pi-hosted.s-late-locked", [], true);
        const lettingGoLate = lateGoesOn("pi-hosted.s-late-letting-go", [], false, true);
        expect("the walk waits no more on one whose window came refused, nor keeps it",
            goneOnRefused, JSON.stringify(Sessions.reopening ?? waitedRefused));
        expect("nor on one no kitty took, which a press asks for again", goneOnUntaken,
            JSON.stringify(waitedUntaken));
        expect("the next waits out the walk's pace", paced, "begun at once");
        expect("and once it has passed, is begun, no pace left standing", wentOn,
            "left queued or paced");
        expect("nor keeps one its patience gave up on, so the walk ends", endedOnLate,
            lateLeft);
        expect("nor one whose window came refused once its patience gave up, so it ends",
            endedOnLateRefused, lateRefusedLeft);
        expect("and holds off a second ask while that window is listed", lateRefusedHolds,
            JSON.stringify(Sessions.refusedAsks));
        expect("but a window of its name come minutes after is a stray, refusing nothing",
            heldOnStray, strayLeft);
        expect("nor waits on one whose window came refused as its patience ends", goneOnWaited,
            waitedLeft);
        expect("nor beside another still late, the walk going on", besideLate.on,
            besideLate.left);
        expect("nor behind the lock, the walk left for the lock's end to settle",
            lockedLate.on, lockedLate.left);
        expect("and the lock's end settles it, the walk ending", lockedLate.ends === true,
            lockedLate.parts);
        expect("nor as the lock lets go, niri not yet given the keys, the lock's end settling it",
            lettingGoLate.on && lettingGoLate.ends === true,
            `${lettingGoLate.left} ${lettingGoLate.parts}`);
        Niri.windows = Object.assign({}, unforged, { "88": forged, "93": cameRefused });
        // A start's window in the sessions kitty is held to its pid too,
        // as any program can name its window as a start's.
        const startedNamed = "pi-session.3";
        const lone = { id: 87, pid: 880, opened: startedNamed };
        const inKitty = { socket: Sessions.sessionsSocket, window: 1 };
        const started = Sessions.windowOf({ opened: startedNamed, kitty: inKitty }, {},
            { [startedNamed]: [lone] });
        expect("nor is one named as a start's in the sessions kitty its window",
            started === null, JSON.stringify(started));
        // With niri listing nothing, the windows daemon's index is read,
        // held to the same pid.
        const indexed = { index: Sessions.niriWindows, kept: Sessions.windowsKept };
        Niri.windows = {};
        Sessions.niriWindows = { pids: { "880": [forged] }, opened: { [named]: [forged] } };
        Sessions.windowsKept = { "window:88": forged };
        const keptWindow = Sessions.windowOf({ presence: hosting }, {}, undefined);
        expect("nor is it a viewer listed in the index, nor its session's window there",
            Sessions.listedNamed(named) === undefined && keptWindow === null,
            `${JSON.stringify(Sessions.listedNamed(named))} ${JSON.stringify(keptWindow)}`);
        Sessions.niriWindows = indexed.index;
        Sessions.windowsKept = indexed.kept;
        // Its kitty started again under a new pid, which the file's watch
        // can miss, its folder made anew: the file is read again before a
        // window with the viewer's app id is refused.
        kittyPidFile.setText("5151\n");
        Sessions.attaching = Object.assign({}, Sessions.attaching, { [named]: Date.now() });
        const anew = { id: 90, pid: 5151, opened: named };
        // A look from a binding (running and the rest) reads no file, so
        // changes nothing those bindings read while they're worked out.
        expect("a look reads no file, so changes no pid its bindings read",
            !Sessions.drawnHere(anew) && Sessions.sessionsKittyPid === "4242",
            Sessions.sessionsKittyPid);
        Niri.windows = Object.assign({}, unforged, { "90": anew });
        Sessions.windowHeard(anew);
        expect("one drawn by the kitty started again is taken as come",
            !Sessions.viewerComing(named), JSON.stringify(Sessions.attaching));
        // Go To reads it again first, its viewer drawn by a kitty since
        // started again, though niri told the shell nothing of it.
        kittyPidFile.setText("6161\n");
        const since = { id: 92, pid: 6161, opened: named };
        Niri.windows = Object.assign({}, unforged, { "92": since });
        Niri.acted = null;
        Sessions.goTo({ address: "FORGED", presence: hosting, attach: view, here: true });
        expect("Go To raises a viewer drawn by a kitty started again since",
            focused(92), JSON.stringify(Niri.acted));
        // And so does Reopen Them All, before its walk judges any viewer.
        kittyPidFile.setText("7171\n");
        Sessions.reopenAll([], () => {}, () => null);
        expect("Reopen Them All reads it before its walk",
            Sessions.sessionsKittyPid === "7171", Sessions.sessionsKittyPid);
        // While its unit starts again, the file is gone, which reads as one
        // saying nothing (Quickshell's FileViewReader::read gives a missing
        // file no text): the pid read last still says which windows are
        // its, rather than any: the window is refused, not taken as come
        // (which would forget the ask, refusal and all).
        kittyPidFile.setText("");
        Sessions.readKittyPid();
        Sessions.attaching = Object.assign({}, Sessions.attaching, { [named]: Date.now() });
        const between = { id: 91, pid: 880, opened: named };
        Niri.windows = Object.assign({}, unforged, { "91": between });
        Sessions.windowHeard(between);
        Niri.windows = unforged;
        expect("while it says none, another program's is still no viewer",
            Sessions.refusedAsks[named] === "91" && Sessions.sessionsKittyPid === "7171",
            `${Sessions.sessionsKittyPid} ${JSON.stringify(Sessions.refusedAsks)}`);
        // A window refused once isn't read for again as it changes, as a
        // stray one retitling would read the file with every title.
        kittyPidFile.setText("880\n");
        Niri.windows = Object.assign({}, unforged, { "91": between });
        Sessions.windowHeard(between);
        Niri.windows = unforged;
        expect("a window refused once reads no file as it changes",
            Sessions.sessionsKittyPid === "7171", Sessions.sessionsKittyPid);
        // A start pi's host took reads the pid first, as Go To does, so a
        // viewer drawn by a kitty started again since is raised, not
        // another opened beside it.
        const startedViewer = "pi-hosted.s-started";
        const footedStart = { address: "q-started", machine: "", name: "Reef" };
        kittyPidFile.setText("8282\n");
        const startedSince = { id: 86, pid: 8282, opened: startedViewer };
        Niri.windows = Object.assign({}, unforged, { "86": startedSince });
        Niri.acted = null;
        const startedFrom = Niri.spawns.length;
        Sessions.viewStarted("harbour-attended", "s-started", startedViewer, "Reef", "/tmp",
            footedStart);
        expect("a start raises its viewer drawn by a kitty started again since",
            focused(86) && Niri.spawns.length === startedFrom,
            `${JSON.stringify(Niri.acted)} ${Niri.spawns.slice(startedFrom).join(" | ")}`);
        // One whose viewer came refused, that window still listed, is said
        // disowned, opening none, as a press of it is, but led by its start,
        // so the foot never reads as the start not taking.
        const disownedStart = "pi-hosted.s-disowned-start";
        const refusedStart = { id: 84, pid: 880, opened: disownedStart };
        Niri.windows = Object.assign({}, unforged, { "84": refusedStart });
        Sessions.refusedAsks = Object.assign({}, Sessions.refusedAsks, { [disownedStart]: "84" });
        Sessions.refusedAt = Object.assign({}, Sessions.refusedAt,
            { [disownedStart]: Date.now() - Sessions.answerPatience - 1 });
        root.unhosted = "";
        root.unhostedWhy = "";
        // Its ask long past what the script could answer for, it takes no
        // focus, as nothing of that ask's can come now.
        const goingBeforeDisowned = Sessions.goingTo;
        Sessions.viewStarted("harbour-attended", "s-disowned-start", disownedStart, "Reef",
            "/tmp", footedStart);
        expect("a start whose viewer came refused is said disowned, as started, opening none",
            root.unhosted === "q-started" && root.unhostedWhy === "startedDisowned"
            && Niri.spawns.length === startedFrom && Sessions.goingTo === goingBeforeDisowned,
            `${root.unhosted} ${root.unhostedWhy} ${JSON.stringify(Sessions.goingTo)} `
                + Niri.spawns.slice(startedFrom).join(" | "));
        Sessions.forgetAsk(disownedStart);
        Sessions.goingTo = goingBeforeDisowned;
        // A start again while the script may still answer for the ask whose
        // window came refused takes the focus its own would, and its own
        // come after is focused and said viewed, led by its start.
        const afterStart = "pi-hosted.s-start-after";
        Niri.windows = unforged;
        Sessions.viewStarted("harbour-attended", "s-start-after", afterStart, "Reef", "/tmp",
            footedStart);
        // A start again while its viewer comes is said opening, led by the
        // start too.
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.viewStarted("harbour-attended", "s-start-after", afterStart, "Reef", "/tmp",
            footedStart);
        const heldStart = `${root.unhosted} ${root.unhostedWhy}`;
        const strayStart = { id: 107, pid: 880, opened: afterStart };
        Niri.windows = Object.assign({}, unforged, { "107": strayStart });
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.windowHeard(strayStart);
        const saidStray = `${root.unhosted} ${root.unhostedWhy}`;
        Sessions.goingTo = null;
        Sessions.viewStarted("harbour-attended", "s-start-after", afterStart, "Reef", "/tmp",
            footedStart);
        const startTook = Sessions.goingTo?.app === afterStart;
        const ownStart = { id: 108, pid: Number(Sessions.sessionsKittyPid), opened: afterStart };
        Niri.windows = Object.assign({}, unforged, { "107": strayStart, "108": ownStart });
        Niri.acted = null;
        root.unhostedWhy = "";
        Sessions.windowHeard(ownStart);
        expect("a start again while its viewer comes is said opening, as started",
            heldStart === "q-started startedOpening", heldStart);
        expect("a start again after a stray takes the focus, its own come said viewed, as started",
            saidStray === "q-started startedDisowned" && startTook && focused(108)
            && root.unhostedWhy === "startedCameAfter",
            `${saidStray} ${startTook} ${JSON.stringify(Niri.acted)} ${root.unhostedWhy}`);
        Sessions.forgetAsk(afterStart);
        Sessions.goingTo = goingBeforeDisowned;
        // And one whose viewer no kitty took is said so, as started too.
        const untakenStart = "pi-hosted.s-untaken-start";
        Niri.windows = unforged;
        const untakenFrom = Niri.spawns.length;
        Sessions.viewStarted("harbour-attended", "s-untaken-start", untakenStart, "Reef",
            "/tmp", footedStart);
        root.unhosted = "";
        root.unhostedWhy = "";
        Sessions.untaken(untakenStart, String(Date.now()));
        expect("a start whose viewer no kitty took is said untaken, as started",
            Niri.spawns.length === untakenFrom + 1 && root.unhosted === "q-started"
            && root.unhostedWhy === "startedUntaken",
            `${root.unhosted} ${root.unhostedWhy} ${Niri.spawns.slice(untakenFrom).join(" | ")}`);
        Sessions.forgetAsk(untakenStart);
        Niri.windows = unforged;
        // The script says why it gave up (untakenFor). A kitty that didn't
        // answer in a minute may yet draw the window, so its press is told
        // that, not that the ask is over, though it's no longer opening, so
        // the next press asks again; a start's as started. One the kitty
        // refused, or with none to ask, is told untaken, as an old script's.
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        const goingBeforeUnanswered = Sessions.goingTo;
        const unansweredNamed = "pi-hosted.s-unanswered";
        const unansweredRow = { address: "UNANSWERED",
            presence: { hosted: true, session: "s-unanswered" },
            attach: view.slice(0, -1).concat(["s-unanswered"]), here: true };
        Sessions.goTo(unansweredRow);
        untell();
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        expect("a press whose kitty didn't answer is told its window may yet come",
            heard() === "UNANSWERED stillComing x1" && !Sessions.viewerComing(unansweredNamed),
            `${heard()} ${Sessions.viewerComing(unansweredNamed)}`);
        // Its window come after all is told so, as the launcher, shut
        // meanwhile, would otherwise open on may yet come (tellOnOpen).
        untell();
        Sessions.windowHeard({ id: 124, pid: 4242, opened: unansweredNamed });
        expect("a press told its window may yet come is told it came, once it does",
            heard() === "UNANSWERED cameAfterAll x1", heard());
        Sessions.forgetAsk(unansweredNamed);
        // Told only within comingPatience, past which a window coming is
        // told nothing, and only for the ask it was told of: a press since
        // asks afresh, its own ask answered or not on its own.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const stillBefore = Sessions.comingPatience;
        Sessions.comingPatience = 0;
        untell();
        Sessions.windowHeard({ id: 130, pid: 4242, opened: unansweredNamed });
        Sessions.comingPatience = stillBefore;
        const pastComing = heard();
        Sessions.forgetAsk(unansweredNamed);
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        // Past answerPatience, as one sooner asks nothing (stillHeld).
        const sinceHad = Sessions.stillSaid[unansweredNamed];
        Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredNamed]:
            Object.assign({}, sinceHad, { at: Date.now() - Sessions.answerPatience - 1 }) });
        Sessions.goTo(unansweredRow);
        untell();
        Sessions.windowHeard({ id: 131, pid: 4242, opened: unansweredNamed });
        expect("a window past comingPatience, or for a press past answerPatience, is told nothing",
            pastComing === "  x0" && heard() === "  x0", `${pastComing} / ${heard()}`);
        Sessions.forgetAsk(unansweredNamed);
        // A kitty started again can't draw what the one before was asked,
        // so a press told its window may yet come of that one is told it
        // didn't, its focus let go, and a window come since is told
        // nothing. A word that the same kitty started, as a repeat of it
        // says, ends nothing.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        Sessions.goTo(unansweredRow);
        const heldGoingTo = Sessions.goingTo?.app;
        untell();
        Sessions.kittyStarted?.();
        const sameKitty = heard();
        kittyPidFile.setText("6161\n");
        untell();
        Sessions.kittyStarted?.();
        const anotherKitty = heard();
        // Read before the window comes, which takes a focus left pointing at
        // it (focusOpened), so the case can't pass on that.
        const lostGoingTo = Sessions.goingTo?.app;
        untell();
        Sessions.windowHeard({ id: 132, pid: 6161, opened: unansweredNamed });
        expect("a press told its window may yet come is told it didn't, its kitty started again",
            sameKitty === "  x0" && anotherKitty === "UNANSWERED untaken x1" && heard() === "  x0",
            `${sameKitty} / ${anotherKitty} / ${heard()}`);
        expect("and the focus its held press took is let go",
            heldGoingTo === unansweredNamed && lostGoingTo !== unansweredNamed,
            `${heldGoingTo} ${lostGoingTo}`);
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        // One told long past comingPatience is forgotten as another kitty
        // starts, told nothing: the launcher, shut meanwhile, would open on
        // it whatever Joel opens it for (tellOnOpen).
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const longHad = Sessions.stillSaid[unansweredNamed];
        Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredNamed]:
            Object.assign({}, longHad, { at: Date.now() - Sessions.comingPatience - 1 }) });
        kittyPidFile.setText("6262\n");
        untell();
        Sessions.kittyStarted?.();
        const longKept = unansweredNamed in Sessions.stillSaid;
        const longLost = `${heard()} ${longKept}`;
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a press told long past comingPatience is told nothing as another kitty starts",
            longLost === "  x0 false", longLost);
        // Asked again of the kitty that didn't answer, it could draw both
        // windows once it catches up, so a press within answerPatience of
        // the give-up is told it may yet come and takes the late tell,
        // asking nothing; past it, the kitty is asked afresh. The press
        // leaves the give-up's time as it was, or each press would hold the
        // viewer another answerPatience, for as long as Joel kept pressing.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const gaveUpAt = Date.now() - 1000;
        Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredNamed]:
            Object.assign({}, Sessions.stillSaid[unansweredNamed], { at: gaveUpAt }) });
        const stillFrom = Niri.spawns.length;
        untell();
        // It went, as its window may yet come: false would have its caller
        // open the launcher over the window Joel waits on.
        const stillWent = Sessions.goTo(unansweredRow);
        const pressedStill = `${heard()} ${spawnsOf(unansweredNamed, stillFrom)}`;
        const stillTook = Sessions.goingTo?.app;
        const stillHad = Sessions.stillSaid[unansweredNamed];
        Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredNamed]:
            Object.assign({}, stillHad, { at: Date.now() - Sessions.answerPatience - 1 }) });
        untell();
        Sessions.goTo(unansweredRow);
        const pressedPast = `${heard()} ${spawnsOf(unansweredNamed, stillFrom)}`;
        expect("a press soon after its kitty didn't answer asks it nothing more, said may yet come",
            stillWent === true && pressedStill === "UNANSWERED stillComing x1 0"
            && pressedPast === "  x0 1", `${stillWent} ${pressedStill} / ${pressedPast}`);
        expect("and takes the focus, the give-up's time left as it was",
            stillTook === unansweredNamed && stillHad?.at === gaveUpAt,
            `${stillTook} ${stillHad?.at - gaveUpAt}`);
        Sessions.forgetAsk(unansweredNamed);
        // Nor does any other asker, Reopen Them All's walk, viewKept or a
        // wake, all of which ask through viewWith.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const askedFrom = Niri.spawns.length;
        const askedStill = Sessions.viewWith(unansweredRow.attach, unansweredNamed, null,
            "held");
        const askedStillSpawns = spawnsOf(unansweredNamed, askedFrom);
        const stillKept = unansweredNamed in Sessions.stillSaid;
        // The walk and viewKept journal why, rather than that one is opening.
        const heldSaid = `${Sessions.unaskedSaid(unansweredNamed)}|`
            + `${Sessions.unaskedSaid("pi-hosted.s-never-asked")}`;
        expect("a viewer held as its kitty didn't answer is journalled so where it isn't asked",
            heldSaid === "the kitty that didn't answer for it may yet draw it|"
                + "one asked for is opening", heldSaid);
        expect("a viewer whose kitty didn't answer moments ago is asked for by no other asker",
            !askedStill && askedStillSpawns === 0 && stillKept,
            `${askedStill} ${askedStillSpawns} ${stillKept}`);
        Sessions.forgetAsk(unansweredNamed);
        // Nor does a wake, the walk's or Joel's, and either keeps where the
        // session slept, as a refused one's wake does: let go, nothing would
        // reopen it there once the hold lapses.
        const sleptHeld = Object.assign({}, unansweredRow, { window: null, kitty: null,
            held: null, presence: { hosted: true, session: "s-unanswered", state: "parked" } });
        const keptBeforeHeld = Sessions.keptPlaces;
        Sessions.keepPlaces(Object.assign({}, keptBeforeHeld, { "s-unanswered": { workspace: 5,
            column: 2, at: 0, slept: true, asleep: true } }));
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const wokeFrom = Niri.spawns.length;
        Sessions.wake(sleptHeld, true);
        const wokeKept = Sessions.keptPlaces["s-unanswered"]?.slept === true;
        untell();
        Sessions.wake(sleptHeld);
        const wokeHeld = `${heard()} ${spawnsOf(unansweredNamed, wokeFrom)} ${wokeKept} `
            + `${Sessions.keptPlaces["s-unanswered"]?.slept === true}`;
        // Joel's wake takes the focus and the late tell, as a held Go To does.
        const wokeTook = `${Sessions.goingTo?.app === unansweredNamed} `
            + `${Sessions.stillSaid[unansweredNamed]?.said?.address}`;
        Sessions.forgetAsk(unansweredNamed);
        Sessions.keepPlaces(keptBeforeHeld);
        expect("a wake while its kitty may yet draw the viewer asks none, keeping where it slept",
            wokeHeld === "UNANSWERED stillComing x1 0 true true", wokeHeld);
        expect("and Joel's held wake takes the focus and the late tell",
            wokeTook === "true UNANSWERED", wokeTook);
        // Held as well where no press held the ask, as the walk's, viewKept's
        // or a wake's, so a press soon after asks nothing and is told the
        // window may yet come; the give-up itself tells nobody.
        const walkFrom = Niri.spawns.length;
        Sessions.viewWith(unansweredRow.attach, unansweredNamed, null, "walked");
        untell();
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        const walkTold = heard();
        untell();
        Sessions.goTo(unansweredRow);
        const pressedAfterWalk = `${walkTold} / ${heard()} `
            + `${spawnsOf(unansweredNamed, walkFrom)}`;
        // The press held is told once its window comes after all.
        untell();
        Sessions.windowHeard({ id: 136, pid: 4242, opened: unansweredNamed });
        const heldCame = heard();
        Sessions.forgetAsk(unansweredNamed);
        expect("a viewer no press held, its kitty quiet moments ago, is asked for by no press",
            pressedAfterWalk === "  x0 / UNANSWERED stillComing x1 1", pressedAfterWalk);
        expect("and the press it held is told its window came after all",
            heldCame === "UNANSWERED cameAfterAll x1", heldCame);
        // Its window coming tells nobody, as nobody was told it may yet come.
        Sessions.viewWith(unansweredRow.attach, unansweredNamed, null, "walked");
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        untell();
        Sessions.windowHeard({ id: 133, pid: 4242, opened: unansweredNamed });
        const walkCame = heard();
        Sessions.forgetAsk(unansweredNamed);
        expect("a window no press waited on, its kitty quiet, tells nobody as it comes",
            walkCame === "  x0", walkCame);
        // A kitty started under another pid ends that hold, telling nobody,
        // as no press was told it may yet come.
        Sessions.viewWith(unansweredRow.attach, unansweredNamed, null, "walked");
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        kittyPidFile.setText("8181\n");
        untell();
        Sessions.kittyStarted();
        const walkHeld = unansweredNamed in Sessions.stillSaid;
        const walkLost = `${heard()} ${walkHeld}`;
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a hold no press made ends as another kitty starts, telling nobody",
            walkLost === "  x0 false", walkLost);
        // Held only for the kitty that didn't answer: one whose pid the file
        // says now, its word it started not yet heard, is asked afresh, as
        // is any where no kitty's pid was known at the give-up.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        kittyPidFile.setText("7676\n");
        const newerFrom = Niri.spawns.length;
        Sessions.goTo(unansweredRow);
        const pressedNewer = spawnsOf(unansweredNamed, newerFrom);
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("");
        Sessions.kittyPidRead = "";
        Sessions.readKittyPid();
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        // A press before any kitty's pid is read asks afresh too, rather
        // than taking no pid for the kitty that didn't answer.
        const blankFrom = Niri.spawns.length;
        Sessions.goTo(unansweredRow);
        const pressedBlank = spawnsOf(unansweredNamed, blankFrom);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        // Nor is it let go as a kitty starts, as no kitty was known to lose
        // it: comingPatience ends it.
        kittyPidFile.setText("7878\n");
        untell();
        // Called plainly, so a kittyStarted gone fails here rather than
        // passing as one that changed nothing.
        Sessions.kittyStarted();
        const unknownStill = unansweredNamed in Sessions.stillSaid;
        const unknownKept = `${heard()} ${unknownStill}`;
        const unknownFrom = Niri.spawns.length;
        Sessions.goTo(unansweredRow);
        const pressedUnknown = spawnsOf(unansweredNamed, unknownFrom);
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a press is held only for a kitty known, the one that didn't answer",
            pressedNewer === 1 && pressedBlank === 1 && pressedUnknown === 1
            && unknownKept === "  x0 true",
            `${pressedNewer} ${pressedBlank} ${pressedUnknown} ${unknownKept}`);
        // A kept viewer whose kitty didn't answer is kept again under it
        // (keepAgain), so a kitty started since asks for it (viewKept): the
        // press holding it, which a held press took over, is told it was
        // asked for again, its focus kept, as the viewer is on its way,
        // rather than that the ask is over while it's made again.
        const restartNamed = "pi-hosted.s-kept-restart";
        const keptBeforeRestart = Sessions.keptPlaces;
        Sessions.keepPlaces({ "s-kept-restart": keptOne("s-kept-restart") });
        const restartFrom = Niri.spawns.length;
        Sessions.viewKept();
        const restartRow = { presence: { hosted: true, session: "s-kept-restart" },
            attach: keptOne("s-kept-restart").waiting, here: true };
        Sessions.goTo(Object.assign({ address: "RESTART" }, restartRow));
        Sessions.untaken(restartNamed, String(Sessions.attaching[restartNamed]), "unanswered");
        const restartKept = keptUnderOf("s-kept-restart");
        Sessions.goTo(Object.assign({ address: "RESTARTED" }, restartRow));
        const restartGoing = Sessions.goingTo;
        kittyPidFile.setText("7777\n");
        untell();
        Sessions.kittyStarted?.();
        expect("a held press whose kept viewer a kitty started since asks for is told asked again",
            restartKept === "4242" && spawnsOf(restartNamed, restartFrom) === 2
            && heard() === "RESTARTED askedAgain x1" && restartGoing?.app === restartNamed
            && Sessions.goingTo === restartGoing
            && Sessions.pressedFor[restartNamed]?.address === "RESTARTED",
            `${restartKept} ${spawnsOf(restartNamed, restartFrom)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        Sessions.forgetAsk(restartNamed);
        Sessions.keepPlaces(keptBeforeRestart);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Niri.windows = unforged;
        const unansweredStart = "pi-hosted.s-unanswered-start";
        Sessions.viewStarted("harbour-attended", "s-unanswered-start", unansweredStart, "Reef",
            "/tmp", footedStart);
        untell();
        Sessions.untaken(unansweredStart, String(Date.now()), "unanswered");
        expect("a start whose kitty didn't answer is told so, as started",
            heard() === "q-started startedStillComing x1", heard());
        untell();
        Sessions.windowHeard({ id: 125, pid: 4242, opened: unansweredStart });
        expect("a start told its window may yet come is told it came, as started",
            heard() === "q-started startedCameAfterAll x1", heard());
        Sessions.forgetAsk(unansweredStart);
        const causedUntaken = ["refused", "none"].map(cause => {
            Sessions.goTo(unansweredRow);
            untell();
            Sessions.untaken(unansweredNamed, String(Date.now()), cause);
            const told = heard();
            Sessions.forgetAsk(unansweredNamed);
            return told;
        }).join(" | ");
        expect("a press whose kitty refused, or that had none to ask, is told untaken",
            causedUntaken === "UNANSWERED untaken x1 | UNANSWERED untaken x1", causedUntaken);
        // A cause it doesn't know, as a later script's may be, is taken as
        // none given, so the ask still ends, its press told untaken.
        Sessions.goTo(unansweredRow);
        untell();
        Sessions.untaken(unansweredNamed, String(Date.now()), "lost");
        expect("a give-up of a cause it doesn't know is taken as untaken",
            heard() === "UNANSWERED untaken x1" && !Sessions.viewerComing(unansweredNamed),
            `${heard()} ${Sessions.viewerComing(unansweredNamed)}`);
        Sessions.forgetAsk(unansweredNamed);
        Sessions.goingTo = goingBeforeUnanswered;
        // A window come refused stays refused while the kitty only didn't
        // answer, as the window may be its own drawn late under a pid read
        // wrong: the press told disowned keeps the focus it took, untold,
        // and a place viewKept let go for the ask is kept again under the
        // pid asked. Heard again without its cause, as the script's
        // fallback sends when qs lost the first reply, it's taken once.
        // One the kitty refused, or with none to ask, was another
        // program's, so the refusal ends.
        const unansweredRefused = "pi-hosted.s-unanswered-refused";
        const refusedLateFor = stray => {
            Niri.windows = unforged;
            Sessions.viewWith(view.slice(0, -1).concat(["s-unanswered-refused"]),
                unansweredRefused, null, "refused late");
            const window = { id: stray, pid: 880, opened: unansweredRefused };
            Niri.windows = Object.assign({}, unforged, { [String(stray)]: window });
            Sessions.windowHeard(window);
            return String(Sessions.refusedAt[unansweredRefused]);
        };
        const unansweredAt = refusedLateFor(123);
        const goingBeforeRefused = Sessions.goingTo;
        Sessions.disownedSaid = Object.assign({}, Sessions.disownedSaid,
            { [unansweredRefused]: { address: "REFUSEDLATE", startedInHost: false } });
        const refusedGoing = { app: unansweredRefused, at: Date.now(),
            from: Sessions.keysAt() };
        Sessions.goingTo = refusedGoing;
        Sessions.keptAsks = Object.assign({}, Sessions.keptAsks, { [unansweredRefused]:
            { id: "s-unanswered-refused", place: keptOne("s-unanswered-refused"),
                under: "4242", down: false } });
        untell();
        Sessions.untaken(unansweredRefused, unansweredAt, "unanswered");
        expect("a refusal stays while the kitty only didn't answer, its press untold",
            unansweredRefused in Sessions.refusedAsks && heard() === "  x0"
            && Sessions.goingTo === refusedGoing,
            `${JSON.stringify(Sessions.refusedAsks)} ${heard()} `
                + `${JSON.stringify(Sessions.goingTo)}`);
        expect("and the place let go for its ask is kept again under the pid asked",
            Sessions.keptPlaces["s-unanswered-refused"]?.keptUnder === "4242"
            && !(unansweredRefused in Sessions.keptAsks),
            `${keptUnderOf("s-unanswered-refused")} `
                + `${JSON.stringify(Object.keys(Sessions.keptAsks))}`);
        Sessions.untaken(unansweredRefused, unansweredAt);
        const refusedRepeated = unansweredRefused in Sessions.refusedAsks;
        // Heard again with its cause, as no script sends but any caller
        // can, the first give-up's time stands, so its hold ends
        // answerPatience after it rather than never.
        const refusalFirstAt = Date.now() - 1000;
        Sessions.refusalKeptAt = Object.assign({}, Sessions.refusalKeptAt,
            { [unansweredRefused]: refusalFirstAt });
        Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredRefused]:
            Object.assign({}, Sessions.stillSaid[unansweredRefused], { at: refusalFirstAt }) });
        Sessions.untaken(unansweredRefused, String(Number(unansweredAt) + 1), "unanswered");
        const refusalRepeatedAt = `${Sessions.refusalKeptAt[unansweredRefused] - refusalFirstAt} `
            + `${Sessions.stillSaid[unansweredRefused]?.at - refusalFirstAt}`;
        expect("a refusal's give-up heard again with its cause leaves the first one's time",
            refusalRepeatedAt === "0 0", refusalRepeatedAt);
        untell();
        Sessions.untaken(unansweredRefused, unansweredAt, "refused");
        expect("heard again without its cause it's taken once, and it ends once refused",
            refusedRepeated && !(unansweredRefused in Sessions.refusedAsks)
            && heard() === "REFUSEDLATE untaken x1" && Sessions.goingTo === null,
            `${refusedRepeated} ${JSON.stringify(Sessions.refusedAsks)} ${heard()}`);
        const keptRefused = Object.assign({}, Sessions.keptPlaces);
        delete keptRefused["s-unanswered-refused"];
        Sessions.keepPlaces(keptRefused);
        Sessions.goingTo = goingBeforeRefused;
        const noneAt = refusedLateFor(126);
        Sessions.untaken(unansweredRefused, noneAt, "none");
        expect("a refusal ends with no kitty to ask",
            !(unansweredRefused in Sessions.refusedAsks), JSON.stringify(Sessions.refusedAsks));
        // A give-up's cause is kept only as long as its repeat can come,
        // so callers naming endless viewers grow nothing.
        const causedStale = "pi-hosted.s-caused-stale";
        // Another's heard moments ago stays, as its repeat may yet come.
        const causedOther = "pi-hosted.s-caused-other";
        Sessions.causedAsks = Object.assign({}, Sessions.causedAsks, { [causedStale]:
            { asked: "1", at: Date.now() - Sessions.answerPatience - 1 },
            [causedOther]: { asked: "2", at: Date.now() - 1000 } });
        Sessions.untaken("pi-hosted.s-caused-fresh", String(Date.now()), "none");
        expect("a give-up's cause is let go once its repeat can't come",
            !(causedStale in Sessions.causedAsks)
            && "pi-hosted.s-caused-fresh" in Sessions.causedAsks
            && Sessions.causedAsks[causedOther]?.asked === "2",
            JSON.stringify(Object.keys(Sessions.causedAsks)));
        Sessions.forgetAsk(unansweredRefused);
        // A press disowned as the kitty didn't answer is told the window
        // came as long as a press told its window may yet come is
        // (comingPatience): the give-up comes about a minute after the ask,
        // past the script's answer. The refusal itself keeps only within
        // answerPatience of the give-up, as a press held by one opens
        // nothing: past it, a stray listed for good would hold the viewer
        // unopened.
        const lateAt = refusedLateFor(127);
        Sessions.disownedSaid = Object.assign({}, Sessions.disownedSaid,
            { [unansweredRefused]: { address: "REFUSEDLATE", startedInHost: false } });
        Sessions.untaken(unansweredRefused, lateAt, "unanswered");
        Sessions.refusedAt = Object.assign({}, Sessions.refusedAt,
            { [unansweredRefused]: Date.now() - Sessions.answerPatience - 1 });
        untell();
        Sessions.windowHeard({ id: 128, pid: 4242, opened: unansweredRefused });
        expect("a disowned press whose kitty didn't answer is told its window came, late",
            heard() === "REFUSEDLATE cameAfterAll x1", heard());
        Sessions.forgetAsk(unansweredRefused);
        const lapsedAt = refusedLateFor(129);
        Sessions.untaken(unansweredRefused, lapsedAt, "unanswered");
        // Both the refusal and any hold it keeps are the give-up's time.
        const keptAtOf = past => {
            Sessions.refusalKeptAt = Object.assign({}, Sessions.refusalKeptAt,
                { [unansweredRefused]: Date.now() - past });
            if (unansweredRefused in Sessions.stillSaid)
                Sessions.stillSaid = Object.assign({}, Sessions.stillSaid, { [unansweredRefused]:
                    Object.assign({}, Sessions.stillSaid[unansweredRefused],
                        { at: Date.now() - past }) });
        };
        keptAtOf(Sessions.answerPatience - 1000);
        const keptLapsing = Sessions.refusedOwn(unansweredRefused);
        keptAtOf(Sessions.answerPatience + 1);
        const lapsed = !Sessions.refusedOwn(unansweredRefused)
            && Sessions.viewWith(view.slice(0, -1).concat(["s-unanswered-refused"]),
                unansweredRefused, null, "refused lapsed");
        expect("a refusal kept as the kitty didn't answer lapses past answerPatience, asked afresh",
            keptLapsing && lapsed, `${keptLapsing} ${lapsed}`);
        // Forgotten with its ask, so a refusal kept again later is bounded
        // from its own give-up, not this one's.
        Sessions.forgetAsk(unansweredRefused);
        expect("a refusal's kept time goes with its ask",
            !(unansweredRefused in Sessions.refusalKeptAt),
            JSON.stringify(Sessions.refusalKeptAt));
        Niri.windows = unforged;
        // A refusal kept as the kitty didn't answer, no press told of it,
        // holds a press as well once its stray closes: asked again, the
        // kitty could draw both windows once it catches up.
        const refusedRow = { address: "REFUSEDLATE",
            presence: { hosted: true, session: "s-unanswered-refused" },
            attach: view.slice(0, -1).concat(["s-unanswered-refused"]), here: true };
        const strayAt = refusedLateFor(134);
        Sessions.untaken(unansweredRefused, strayAt, "unanswered");
        Niri.windows = unforged;
        const strayFrom = Niri.spawns.length;
        untell();
        Sessions.goTo(refusedRow);
        const pressedAfterStray = `${heard()} ${spawnsOf(unansweredRefused, strayFrom)}`;
        Sessions.forgetAsk(unansweredRefused);
        expect("a refusal no press was told of holds a press once its stray closes",
            pressedAfterStray === "REFUSEDLATE stillComing x1 0", pressedAfterStray);
        // A kitty started under another pid ends the refusal kept on its
        // give-up too: the kitty that may have drawn the refused window under
        // a pid read wrong is gone, its windows with it, so the stray still
        // listed is another program's, and a press opens its own beside it.
        const restartedAt = refusedLateFor(135);
        Sessions.untaken(unansweredRefused, restartedAt, "unanswered");
        kittyPidFile.setText("8383\n");
        Sessions.kittyStarted();
        const restartedFrom = Niri.spawns.length;
        untell();
        Sessions.goTo(refusedRow);
        const pressedAfterRestart = `${heard()} ${spawnsOf(unansweredRefused, restartedFrom)}`;
        Sessions.forgetAsk(unansweredRefused);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Niri.windows = unforged;
        expect("a refusal kept as its kitty didn't answer ends as another kitty starts",
            pressedAfterRestart === "REFUSEDLATE unowned x1 1", pressedAfterRestart);
        // A press told disowned after that give-up is the one told as a kitty
        // starts since, its focus let go, as it would be told the window came:
        // untold, its foot would keep saying disowned while a press opens it.
        const goingBeforeLater = Sessions.goingTo;
        const laterAt = refusedLateFor(137);
        Sessions.untaken(unansweredRefused, laterAt, "unanswered");
        Sessions.goTo(refusedRow);
        kittyPidFile.setText("8484\n");
        untell();
        Sessions.kittyStarted();
        const disownedLost = `${heard()} ${Sessions.goingTo?.app ?? null}`;
        Sessions.forgetAsk(unansweredRefused);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Niri.windows = unforged;
        Sessions.goingTo = goingBeforeLater;
        expect("a press told disowned after the give-up is told as another kitty starts",
            disownedLost === "REFUSEDLATE untaken x1 null", disownedLost);
        // A place kept again on that give-up is asked of the new kitty, the
        // press told disowned at the refusal told it's asked again, its focus
        // kept: the refusal ends before viewKept looks, or it would keep the
        // place unasked while the stray stays.
        const keptAgainAt = refusedLateFor(138);
        const goingBeforeKept = Sessions.goingTo;
        Sessions.disownedSaid = Object.assign({}, Sessions.disownedSaid,
            { [unansweredRefused]: { address: "REFUSEDLATE", startedInHost: false } });
        Sessions.goingTo = { app: unansweredRefused, at: Date.now(), from: Sessions.keysAt() };
        Sessions.keptAsks = Object.assign({}, Sessions.keptAsks, { [unansweredRefused]:
            { id: "s-unanswered-refused", place: keptOne("s-unanswered-refused"),
                under: "4242", down: false } });
        Sessions.untaken(unansweredRefused, keptAgainAt, "unanswered");
        kittyPidFile.setText("8585\n");
        const keptAgainFrom = Niri.spawns.length;
        untell();
        Sessions.kittyStarted();
        const keptAgainTold = `${heard()} ${spawnsOf(unansweredRefused, keptAgainFrom)} `
            + `${Sessions.goingTo?.app === unansweredRefused}`;
        Sessions.forgetAsk(unansweredRefused);
        const keptAgainPlaces = Object.assign({}, Sessions.keptPlaces);
        delete keptAgainPlaces["s-unanswered-refused"];
        Sessions.keepPlaces(keptAgainPlaces);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        Niri.windows = unforged;
        Sessions.goingTo = goingBeforeKept;
        expect("a place kept on a refusal a kitty started since ends is asked of it, told so",
            keptAgainTold === "REFUSEDLATE askedAgain x1 1 true", keptAgainTold);
        // A press as the kitty's unit starts again, its pid file saying none,
        // asks afresh: the kitty that didn't answer is gone, and the script
        // waits for the one coming.
        Sessions.goTo(unansweredRow);
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        kittyPidFile.setText("");
        const restartGapFrom = Niri.spawns.length;
        Sessions.goTo(unansweredRow);
        const pressedInGap = spawnsOf(unansweredNamed, restartGapFrom);
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a press as the kitty's unit starts again asks afresh",
            pressedInGap === 1, String(pressedInGap));
        // A give-up is held under the kitty up as it's heard, its pid read
        // then, as the shell may have missed its word it started: held under
        // the one before, a press after the file's next read would ask the
        // quiet one again.
        Sessions.goTo(unansweredRow);
        kittyPidFile.setText("5959\n");
        Sessions.untaken(unansweredNamed, String(Date.now()), "unanswered");
        Sessions.readKittyPid();
        const missedFrom = Niri.spawns.length;
        untell();
        Sessions.goTo(unansweredRow);
        const pressedMissed = `${heard()} ${spawnsOf(unansweredNamed, missedFrom)}`;
        Sessions.forgetAsk(unansweredNamed);
        kittyPidFile.setText("4242\n");
        Sessions.readKittyPid();
        expect("a give-up is held under the kitty up as it's heard",
            pressedMissed === "UNANSWERED stillComing x1 0", pressedMissed);
        // A kitty down as its kept viewer is asked, its pid written but
        // not yet listening when the script gave up on the socket, was never
        // asked: the place is kept under the pid before, so that kitty is
        // asked now, as its word it started came before the give-up.
        const noneNamed = "pi-hosted.s-kept-none";
        Sessions.keepPlaces({ "s-kept-none": keptOne("s-kept-none") });
        const noneFrom = Niri.spawns.length;
        kittyPidFile.setText("\n");
        Sessions.viewKept();
        kittyPidFile.setText("5656\n");
        Sessions.kittyStarted?.();
        Sessions.untaken(noneNamed, String(Sessions.attaching[noneNamed]), "none");
        expect("a kitty up but unasked as the script gave up on its socket is asked for it",
            spawnsOf(noneNamed, noneFrom) === 2 && keptUnderOf("s-kept-none") === "4242",
            `${spawnsOf(noneNamed, noneFrom)} ${keptUnderOf("s-kept-none")}`);
        Sessions.untaken(noneNamed, String(Sessions.attaching[noneNamed]));
        Sessions.forgetAsk(noneNamed);
        // One whose kitty come back refused, or didn't answer, was asked:
        // kept under the kitty up at the give-up, it isn't asked again at
        // once, as one that only didn't answer may yet draw its window.
        const keptBeforeCauses = Sessions.keptPlaces;
        const askedCauses = [["refused", "5757"], ["unanswered", "5858"]].map(([cause, pid]) => {
            const id = `s-kept-${cause}`;
            const named = `pi-hosted.${id}`;
            Sessions.keepPlaces({ [id]: keptOne(id) });
            const from = Niri.spawns.length;
            kittyPidFile.setText("\n");
            Sessions.viewKept();
            kittyPidFile.setText(`${pid}\n`);
            Sessions.kittyStarted?.();
            Sessions.untaken(named, String(Sessions.attaching[named]), cause);
            return `${spawnsOf(named, from)} ${keptUnderOf(id)}`;
        }).join(" | ");
        expect("a kitty come back that refused, or didn't answer, is taken as asked",
            askedCauses === "1 5757 | 1 5858", askedCauses);
        Sessions.keepPlaces(keptBeforeCauses);
        kittyPidFile.setText("");
        Sessions.kittyPidRead = "";
        if (failed.length > 0)
            throw new Error(failed.join("; "));
    }

    property string unjoined: ""
    property string unhosted: ""
    property string unhostedWhy: ""
    // What a case does as a press is told unhosted, as the launcher
    // opening to say it does.
    property var atUnhosted: null
    // How many times a press was told since a case last counted.
    property int unhostedTold: 0
    // The last that Go To couldn't open, in a terminal it can't reach.
    property string unreached: ""
    // Whom Sessions said it was waking as Go To's refusal came.
    property string wakingSaid: ""
    property bool steered: false
    // What the node said of waking the one parked elsewhere.
    property string strayed: ""
    // The act its refusal named.
    property string strayedAct: ""
    property string unfiledAct: ""
    property string unfiled: ""
    // How each Wake left asleep was said, by its address: "unfenced" for
    // one it might bring back unfenced, else the node's refusal as said.
    property var asleep: ({})
    // Each steer the node was asked, and whether the one parked had been
    // woken by then.
    property var steers: []

    // A steer is asked of the node, whose refusal is said.
    Connections {
        target: Sessions

        function onUnjoined(session) {
            root.unjoined = session.address;
        }

        // A node out of reach refuses a wake as it's asked, before wake()
        // returns, as PiSource's steer does with no node.
        function onGoneToChanged() {
            const gone = Sessions.goneTo;
            if (root.refuseAtOnce !== "" && gone?.deciding === true
                && gone.address === root.refuseAtOnce)
                Sessions.steered(root.refuseAtOnce, { error: { message: "out of reach" } },
                    "wake");
        }

        function onWakeRefusedAtOnce(session) {
            root.atOnce = root.atOnce.concat([`opened for ${session.address}`]);
        }

        // Counted first, so a tell to no press is counted too (heard),
        // rather than lost to the throw its address makes.
        function onUnhosted(session, why) {
            root.unhostedTold += 1;
            root.unhosted = session.address;
            root.unhostedWhy = why ?? "";
            if (root.atUnhosted !== null)
                root.atUnhosted();
        }

        function onUnopened(session) {
            root.unreached = session.address;
            root.wakingSaid = Sessions.waking;
        }

        function onUnfenced(session) {
            root.expect(`${session.address} is said unfenced once`,
                !(session.address in root.asleep), JSON.stringify(root.asleep));
            root.asleep = Object.assign({}, root.asleep, { [session.address]: "unfenced" });
        }

        function onUnsteered(session, why, act) {
            try {
                root.unsteeredAt = root.unsteeredAt.concat([session.address]);
                // One Wake mustn't reopen, or can't, is said as the node
                // refused it (reopensUnwoken); one it reopens never is.
                if (session.address === "STRAY") {
                    root.strayed = why;
                    root.strayedAct = act;
                    return;
                }
                // One refused at once, inside its wake: whether its press still decided.
                if (session.address === root.refuseAtOnce) {
                    root.atOnce = root.atOnce.concat([Sessions.goneTo?.deciding === true
                        ? "deciding" : "decided"]);
                    return;
                }
                // One with no session file to reopen is said so too.
                if (session.address === "NOFILE") {
                    root.unfiled = why;
                    root.unfiledAct = act;
                    return;
                }
                if (session.address === "FENCED" || session.address === "UNSAID") {
                    root.asleep = Object.assign({}, root.asleep, { [session.address]: why });
                    return;
                }
                // One Wake reopens, said as refused, is said as itself.
                if (["ORPHAN", "WARDED", "HEDGED"].includes(session.address)) {
                    root.expect(`${session.address} reopens, never said as refused`, false, why);
                    return;
                }
                root.expect("a steer elsewhere is refused by the node, saying why",
                    session.address === "FARAWY" && session.machine === "lighthouse"
                    && why === "lighthouse is out of reach, so FARAWY can't be told now", why);
                root.expect("and names the act it refused, never a wake", act === "pause", act);
                // Its caller is told after the refusal is said.
                Qt.callLater(() => {
                    try {
                        root.expect("its caller told not put, the refusal, and that it was sent",
                            JSON.stringify(root.farawyTold) === JSON.stringify([false,
                                "lighthouse is out of reach, so FARAWY can't be told now", true]),
                            JSON.stringify(root.farawyTold));
                    } catch (error) {
                        root.fail(error.message);
                    }
                });
                const asked = root.steers.find(one => one.ask.address === "FARAWY")?.ask;
                root.expect("the node is asked with the steer, its address as the mesh writes it",
                    asked?.steer?.act === "pause" && asked?.steer?.from === "joel",
                    JSON.stringify(asked));
                root.steered = true;
                Qt.callLater(root.check);
            } catch (error) {
                root.fail(error.message);
            }
        }
    }

    // The node's end of the shell's watch, so the node can tell it more,
    // and be lost.
    property var answering: null

    // Tells the shell's watch a change, as the node does.
    function tell(change) {
        answering.write(`${JSON.stringify(Object.assign({ id: root.watchId }, change))}\n`);
        answering.flush();
    }
    property var watchId: null
    // The fields each watch of sessions was asked to be sent for, or null
    // for every change, and whether one was asked again under its id.
    property var whens: []
    property bool rewatched: false
    // The fields the watch of machines was asked to be sent for.
    property var markWhen: null
    // Its answer moves nothing else a stage here waits on, so it's looked at again as it
    // comes.
    readonly property bool markAnswered: PiSource.markKind?.answered === true
    onMarkAnsweredChanged: Qt.callLater(check)

    // A stand-in for the machine's node, listening only once asked, which
    // speaks the daemon interface as mycelium's does (its PROTOCOL.md, The
    // Daemon Interface): hello, a watch of sessions answered with each
    // whole, then each change saying only what differs, and a steer, which
    // it refuses for the one elsewhere, as for a machine out of reach.
    SocketServer {
        id: node
        active: false
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: asked
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    } else if (ask.ask === "watch" && ask.kind === "session"
                        && ask.keys === undefined) {
                        root.whens = root.whens.concat([ask.when ?? null]);
                        if (root.answering === asked && ask.id === root.watchId) {
                            // Asked again under its id, which nothing
                            // does now: the shell once asked so as the
                            // launcher showed a session, for all the node
                            // had held back.
                            root.rewatched = true;
                            Qt.callLater(root.check);
                            return;
                        }
                        // The connection watching sessions, which pi's
                        // source makes beside its watches of runs and talks.
                        root.answering = asked;
                        root.watchId = ask.id;
                        answer = { id: ask.id, records: root.sessions() };
                    } else if (ask.ask === "watch" && (ask.kind === "run" || ask.kind === "talk")) {
                        answer = { id: ask.id, records: [] };
                    } else if (ask.ask === "watch" && ask.kind === "machine") {
                        // pi's source watches the realm's machines for the mark of
                        // whether Joel is at his desktop; this node lists none, so
                        // he's marked nowhere until a case says a record itself.
                        root.markWhen = ask.when ?? null;
                        answer = { id: ask.id, records: [] };
                    } else if (ask.ask === "steer") {
                        root.steers = root.steers.concat([{ ask: ask }]);
                        // A wake of one no holder keeps this boot is
                        // refused as the node refuses it.
                        const unheld = ask.steer?.act === "wake"
                            && ["ORPHAN", "STRAY", "NOFILE", "FENCED", "WARDED", "HEDGED",
                                "UNSAID", "ALIVE"].includes(ask.address);
                        answer = ask.address === "FARAWY" ? { id: ask.id, error: {
                            code: "refused",
                            message: "lighthouse is out of reach, so FARAWY can't be told now"
                        } } : unheld ? { id: ask.id, error: { code: "refused",
                            message: `${ask.address} isn't parked with a holder to wake it`
                                + " this boot" } }
                        : { id: ask.id, steered: { machine: Sessions.machine } };
                        Qt.callLater(root.check);
                    } else {
                        root.fail(`an ask the shell has no need of: ${line}`);
                        answer = { id: ask.id, error: { code: "unknown-ask", message: line } };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    // What the shell asked of the agents daemon, past its hello and watch,
    // each ask whole.
    property var agentsAsked: []
    // Each ask the shell asked it to put off, its session's address and
    // the ask's name.
    property var notNowAsked: []
    onNotNowAskedChanged: Qt.callLater(check)
    // Each ask the shell asked it to bring back, named the same, and each
    // it asked put off for the daemon's hour alone, which it asks of none:
    // what he saves stands in Later until he brings it back (wants.rs).
    property var backAsked: []
    property var hourAsked: []
    // Each answer the shell asked it to keep for a session nothing hears.
    property var answersAsked: []
    // How many of those the daemon had heard as the forgetting stage read
    // them, so the stages after read only what came since: counted from
    // the file's start, each moved with every put-off a case above added.
    property int notNowHeard: 0
    // Whether forgetting has asked for the last boot's to be put off.
    property bool lastBootAsked: false
    // What the shell told the daemon of the windows here on sessions other
    // machines run: each joined, and each whose join was cut.
    property var joinsAsked: []
    onJoinsAskedChanged: Qt.callLater(check)
    // What the agents daemon says as it hears `ask` of a join: one cut is
    // offered, by the way "shut", and one joined is offered no more.
    function shutTold(ask) {
        const at = "2026-12-09T01:24:07.000Z";
        const one = { id: "r-far", address: ask.address, title: "Far Away", cwd: "",
            machine: "lighthouse", shut: { from: "lighthouse", at: at },
            attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", "r-far"] };
        return ask.ask === "joined"
            ? { id: "all", changed: [], gone: ["reopen:agents:r-far"] }
            : { id: "all", changed: [{ key: "reopen:agents:r-far", kind: "reopen",
                order: 9 * 1024, way: "shut", from: "lighthouse", at: at, session: one }],
                gone: [] };
    }
    // What the shell told the daemon of the places kept, apart from what
    // Joel says of the sessions to reopen.
    property var placesAsked: []

    // What the agents daemon serves of the sessions to reopen, as its
    // reopen.rs works them out of what the harness's restore.json kept
    // (modules/agents, whose tests say which are offered and why): the
    // last boot's first, then those offered apart, the newest first, and
    // the boot they're of. Answered out of order, as a watch's answer may
    // be, so each is placed by its own.
    function reopenRecords() {
        const session = (id, address, title, fields) => Object.assign(
            { id, address, title, cwd: "/tmp", lostAt: 1 }, fields);
        const far = ["ssh", "-t", "lighthouse", "mycelium", "attach", "s-far"];
        const offered = [
            ["boot", session("s-before", "BEFORE", "Harbour",
                { env: { PI_SANDBOX: "fence; rm -rf ~", LD_PRELOAD: "/tmp/x.so" } })],
            ["boot", session("s-fresh", "FRESH7", "Fresh", { fresh: true, quest: "QEST-FRESH",
                env: { PI_SANDBOX: "fence", PI_SPAWNER: "on" } })],
            ["boot", session("s-given-back", "GIVENB", "Given Back",
                { cwd: "/given-back", windowless: true })],
            ["boot", session("s-hosted", "HOSTED", "Hosted", { hosted: true })],
            ["boot", session("s-far", "FARLST", "Far",
                { lostAt: "", machine: "lighthouse", attach: far })],
            ["carried", session("s-ferry", "FERRYQ", "Ferry", { lostAt: "",
                carried: { from: "lighthouse", at: "2026-10-30T12:00:00Z" } })],
            ["released", session("s-freed", "FREEDQ", "Freed", { lostAt: "",
                released: { from: "attended", at: "2026-10-30T11:00:00Z" } })],
            ["carried", session("s-ferried", "FERRID", "Ferried", { lostAt: "",
                carried: { from: "lighthouse", at: "2026-10-30T10:00:00Z" } })]
        ];
        return offered.map(([way, one], at) => ({ key: `reopen:agents:${one.id}`,
            kind: "reopen", order: (at + 1) * 1024, way, session: one })).reverse()
            .concat([{ key: "restoring:agents", kind: "restoring",
                restoring: { boot: "an-earlier-boot" } },
            { key: "arrangement:agents", kind: "arrangement", arrangement: { v: 1,
                boots: { "an-earlier-boot": { "s-elsewhere": { output: "DP-4", workspace: 2,
                    column: 1, tile: 1 } } },
                others: { "an-earlier-boot": [{ app: "slack", title: "Slack" }] } } },
            { key: "kept-places:agents", kind: "kept-places", places: {
                "s-moving": { workspace: 6, column: 1, at: Date.now() } } },
            // What two running sessions ask Joel, as the daemon judges it:
            // one stopped on his keys since now, which rings, and one whose
            // run is stuck, which For You lists but never rings for.
            { key: "want:agents:LIVE01", kind: "want", address: "LIVE01",
                since: new Date().toISOString(), rings: true, known: "LIVE01 question-1",
                wants: "question", said: "Which tide?" },
            { key: "want:agents:OTHER2", kind: "want", address: "OTHER2",
                since: new Date().toISOString(), rings: false, known: "OTHER2 blocked",
                answers: { offers: [{ label: "Try Again" }] } },
            // And one out of reach asking a yes, its answers served, which would ring were
            // there a way to act on it (Waiting.js's reachable).
            // It offers answers as the daemon serves a look said as a want,
            // so what it says and offers is marked where it's put off.
            { key: "want:agents:OUTRCH", kind: "want", address: "OUTRCH",
                since: new Date().toISOString(), rings: true, known: "OUTRCH approval-1",
                wants: "approval", said: "Look: The tide table at three depths",
                whole: "The tide table at three depths, with the six changes asked for",
                sum: "0f1e2d3c4b5a6978",
                answers: { offers: [{ label: "Yes" }], own: false, choices: [
                    { value: "keep", label: "Keep It", description: "", recommended: false },
                    { value: "again", label: "Start Again", description: "",
                        recommended: false }] } },
            // And one Joel put off, which rings for nothing until its hour's
            // over.
            // One of a session not listed here that asked before this shell began.
            { key: "want:agents:STOOD9", kind: "want", address: "STOOD9",
                since: "2026-12-01T00:00:00.000Z", rings: true, known: "STOOD9 question-0",
                wants: "question", said: "Which shore?" },
            { key: "want:agents:NOWIN6", kind: "want", address: "NOWIN6",
                since: new Date().toISOString(), rings: false, putOff: true,
                known: "NOWIN6 question@now" }]);
    }

    // A stand-in for the agents daemon (modules/agents), speaking the
    // daemon interface: hello, a watch of Agents' place's sessions to
    // reopen answered whole, and the asks Joel's word on them makes, each
    // answered and its change told as the daemon tells it: one forgotten
    // goes, and putting off the last boot takes its sessions.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: agentsAsk
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const said = lines => {
                        for (const one of lines)
                            agentsAsk.write(`${JSON.stringify(one)}\n`);
                        agentsAsk.flush();
                    };
                    if (ask.ask === "hello") {
                        said([{ id: ask.id, version: 1, domain: "agents", state: "answering" }]);
                        return;
                    }
                    if (ask.ask === "watch") {
                        const watched = JSON.stringify([ask.kind, ask.place]);
                        // The asks he answered, watched apart: none is held as it begins.
                        if (watched === '[["answer-held"],"agents"]') {
                            said([{ id: ask.id, records: [] }]);
                            return;
                        }
                        if (watched
                            !== '[["reopen","restoring","to-reopen","arrangement","kept-places",'
                                + '"want"],'
                                + '"agents"]')
                            root.fail(`a watch the shell has no need of: ${line}`);
                        said([{ id: ask.id, records: root.reopenRecords() }]);
                        return;
                    }
                    if (ask.ask === "keep-places") {
                        root.placesAsked = root.placesAsked.concat([ask]);
                        said([{ id: ask.id, kept: Object.keys(ask.places ?? {}).length }]);
                        return;
                    }
                    if (ask.ask === "joined" || ask.ask === "join-shut") {
                        root.joinsAsked = root.joinsAsked.concat([ask]);
                        said([{ id: ask.id, [ask.ask]: ask.address }].concat(
                            root.joinsTold ? [root.shutTold(ask)] : []));
                        return;
                    }
                    // An ask Joel puts off, answered as the daemon does
                    // (wants.rs's `answered`) and told of in no record:
                    // Sessions keeps it itself.
                    if (ask.ask === "not-now") {
                        // One he brings back is kept apart, and so is one
                        // asked put off with no word that it is for later.
                        const named = [`${ask.address} ${ask.known}`];
                        if (ask.back === true)
                            root.backAsked = root.backAsked.concat(named);
                        else if (ask.later !== true)
                            root.hourAsked = root.hourAsked.concat(named);
                        else
                            root.notNowAsked = root.notNowAsked.concat(named);
                        const kept = ask.later === true ? { later: true } : { forMs: 3600000 };
                        said([Object.assign({ id: ask.id }, ask.back === true
                            ? { back: ask.known } : Object.assign({ putOff: ask.known }, kept))]);
                        return;
                    }
                    // His answer to what an unheard session asked, kept as
                    // the daemon answers one it keeps.
                    if (ask.ask === "answer") {
                        root.answersAsked = root.answersAsked.concat([ask]);
                        said([{ id: ask.id, kept: ask.address }]);
                        return;
                    }
                    root.agentsAsked = root.agentsAsked.concat([ask]);
                    const boot = root.reopenRecords().filter(one => one.way === "boot")
                        .map(one => one.key);
                    if (ask.ask === "forget")
                        said([{ id: ask.id, forgot: ask.session },
                            { id: "all", changed: [], gone: [`reopen:agents:${ask.session}`] }]);
                    else if (ask.ask === "put-off")
                        said([{ id: ask.id, "put-off": true },
                            { id: "all", changed: [], gone: boot }]);
                    else
                        root.fail(`an ask of the agents daemon the shell has no need of: ${line}`);
                    Qt.callLater(root.check);
                }
            }
        }
    }

    function terminal(scope, window) {
        return { driverId: "kitty", kind: "kitty-window", hostId: "here", value: window,
            scope: scope };
    }

    // The sessions the node holds, as records of the daemon interface.
    function sessions() {
        const now = new Date().toISOString();
        const record = (id, fields) => Object.assign({
            key: `session:${id}`, kind: "session", heard: Date.now(), id: id, at: now,
            groups: [], title: "", window: null, held: null
        }, fields);
        // One here, standing as the node says: running, or closed once
        // ended, unless it's said otherwise.
        const here = (address, state, presence, standing) => record(`s-${address}`, {
            address: address, machine: Sessions.machine, here: true, state: state,
            standing: standing ?? (state === "ended" ? "closed" : "running"),
            presence: Object.assign({ session: `s-${address}`, addresses: [address] }, presence)
        });
        // One on another machine, running unless the node passes it over.
        const far = (id, address, state, at, attach, standing, more) => record(id, {
            address: address, machine: "lighthouse", here: false, state: state, at: at,
            attach: attach, standing: standing,
            presence: Object.assign({ addresses: [address], title: `\u03c0 - ${address} - /far`,
                busy: true }, more)
        });
        return [
            here("LIVE01", "busy", { busy: true, title: "\u03c0 - Live One - core.nix",
                terminal: terminal("unix:@kitty-500", "3") }),
            // In the second of kitty 600's two windows, which the node
            // says was opened as pi-session.7.
            Object.assign(here("OTHER2", "idle", {
                title: "\u03c0 - Lighth\u2026 - wrong",
                questInfo: { id: "QEST-20261106-OTHER2", title: "Lighthouse - Keep It Lit",
                    short: "OTHER2", status: "active" },
                cwd: "/home/me/lamp/", terminal: terminal("unix:@kitty-600", "4"),
                // Showing Joel a look that asks nothing back, as a session raises one
                // no launcher reads from its folder.
                wants: { kind: "approval", said: "Look: A review posted", since: now,
                    ask: { choices: [{ value: "seen", label: "Just See" }] } }
            }), { window: { terminal: "kitty", id: "4", within: "unix:@kitty-600",
                app_id: "pi-session.7" } }),
            // In a kitty niri shows no window of, asking Joel what he put
            // off for an hour.
            here("NOWIN6", "idle", { terminal: terminal("unix:@kitty-700", "2"),
                wants: { kind: "question", said: "Shall I?", since: now } }),
            here("ENDED3", "ended", {}),
            // Parked, as the node tells of one: ended, saying it's parked.
            Object.assign(here("NAPPER", "ended", { state: "parked", busy: false,
                title: "\u03c0 - Napper - core.nix" }, "parked"),
            { window: { terminal: "kitty", id: "1", within: "unix:@kitty-800",
                app_id: "pi-spawned.9" } }),
            // Parked in a kitty whose window was opened with no app id.
            Object.assign(here("DOZER4", "ended", { state: "parked", busy: false,
                title: "\u03c0 - Dozer - core.nix" }, "parked"),
            { window: { terminal: "kitty", id: "5", within: "unix:@kitty-950" } }),
            // Closed, though each record says parked: its marker gone, or
            // laid before this boot, which the node sees and the shell
            // needn't.
            here("WOKEN8", "ended", { state: "parked" }),
            here("STALE7", "ended", { state: "parked",
                owner: { pid: 4242, bootId: "an-earlier-boot" } }),
            // Orchestrated from there, its orchestrator's workspace here
            // named for it.
            far("r-far", "FARAWY", "busy", now, "mycelium attach r-far", "running",
                { orchestratedBy: "FARLED" }),
            // Out of reach, so with no words to join it, asking Joel for a yes; marked so
            // long ago that it rides no redial as the clock reads.
            far("r-out", "OUTRCH", "unreachable", now, null, "running",
                { wants: { kind: "approval", said: "Push it?", since: now },
                    unreachableSince: 1796000000000 }),
            // Out of reach too and at rest, its want only showing Joel something to read,
            // marked at the same instant.
            far("r-shw", "OUTSHW", "unreachable", now, null, "running",
                { busy: false, wants: { kind: "approval", said: "Look: Read It", since: now,
                    ask: { choices: [{ value: "seen", label: "Just See" }] } },
                    unreachableSince: 1796000000000 }),
            // Last heard of before this boot, so the node says nothing of
            // how it stands.
            far("r-old", "OLDONE", "busy", "2000-01-01T00:00:00Z", "mycelium attach r-old")
        ];
    }

    Timer {
        interval: 30000
        running: true
        onTriggered: root.fail(`still at ${root.stage}: ${root.addresses()}`)
    }
}
