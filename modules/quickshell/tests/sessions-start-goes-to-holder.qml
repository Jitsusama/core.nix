pragma ComponentBehavior: Bound
// Starts sessions on quests as a quest's row, a machine's row and Wherever
// It Fits do (modules/quickshell/Sessions.qml's start and startOn), with
// niri, the machine's node, the harness's decider and the realm's mycelium
// stood in (tests/stand-ins): the node holds one session running here,
// one running on another machine and one parked here, and the decider
// names one of them as holding each quest named QEST-HELD-...
// (stand-ins/spawn-decide.sh). Joel forbade a second session on a hypha a
// live one extends (17 Dec 2026: "No session is started onto a hypha
// another live session extends, except to take that session's place"),
// and the launcher's start asked for a new pi all the same. So a start on
// a quest a session holds goes to that session's row, woken first where
// it is parked, found by its address or, named by none, by its session's
// id, and starts none: no window of pi's opens and the node is asked for
// no start, here, on another machine or wherever the node would place
// it. One the decider names that the shell lists no row of starts none
// either and says so at the launcher's foot, with the machine the decider
// said where it said one. A quest nobody holds starts as it always did,
// as does one whose decider fails, as one older than the ask does, or
// says nothing in time; and a start on no quest asks the decider nothing.
// It exits 0 once that holds, and otherwise 1, saying what didn't. The
// check reads what the shell wrote for the line of each end.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

ShellRoot {
    id: root

    // A folder that is there, for each start to be asked in.
    readonly property string folder: `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`
    // What asks the node for a start on the machine named, on `quest`.
    function there(on, quest) {
        return `--realm harbour start${on === "" ? "" : ` --need machine=${on}`}`
            + (on === "" ? ` --folder ${root.folder}` : "")
            + ` --${quest === "" ? "" : ` env QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`} pi`;
    }
    // Each start in turn: what is pressed, what the decider is asked for
    // it (`asks`, none where left out) and what came of it (seen).
    readonly property var steps: [
        { path: "a start on a quest a session running here holds goes to it and starts none",
            press: () => Sessions.start("QEST-HELD-LIVE", root.folder, "Live Reef"),
            asks: [`started QEST-HELD-LIVE in ${root.folder}`],
            meant: { went: "LIVEAA", windows: 0, there: [], steers: [], foot: [],
                said: ["went to LIVEAA, which holds QEST-HELD-LIVE, and started none"] } },
        { path: "one a session on another machine holds goes to that one",
            press: () => Sessions.start("QEST-HELD-AWAY", root.folder, "Away Reef"),
            asks: [`started QEST-HELD-AWAY in ${root.folder}`],
            meant: { went: "AWAYBB", windows: 0, there: [], steers: [], foot: [],
                said: ["went to AWAYBB, which holds QEST-HELD-AWAY, and started none"] } },
        { path: "one a parked session holds wakes it and goes to it",
            press: () => Sessions.start("QEST-HELD-NAP", root.folder, "Nap Reef"),
            asks: [`started QEST-HELD-NAP in ${root.folder}`],
            meant: { went: "NAPPCC", windows: 0, there: [], steers: ["NAPPCC wake"], foot: [],
                said: ["went to NAPPCC, which holds QEST-HELD-NAP, and started none"] } },
        { path: "one whose holder is named by its session alone goes to that session's row",
            press: () => Sessions.start("QEST-HELD-BARE", root.folder, "Bare Reef"),
            asks: [`started QEST-HELD-BARE in ${root.folder}`],
            meant: { went: "LIVEAA", windows: 0, there: [], steers: [], foot: [],
                said: ["went to LIVEAA, which holds QEST-HELD-BARE, and started none"] } },
        { path: "one whose holder the shell lists no row of starts none, and the foot says so",
            press: () => Sessions.start("QEST-HELD-GONE", root.folder, "Gone Reef"),
            asks: [`started QEST-HELD-GONE in ${root.folder}`],
            meant: { went: "", windows: 0, there: [], steers: [],
                foot: ["Gone Reef on lighthouse: holderUnlisted"],
                said: ["started none on QEST-HELD-GONE, which a session not listed here holds"] } },
        { path: "and of one on no machine the decider can say, the foot names none",
            press: () => Sessions.start("QEST-HELD-ADRIFT", root.folder, "Adrift Reef"),
            asks: [`started QEST-HELD-ADRIFT in ${root.folder}`],
            meant: { went: "", windows: 0, there: [], steers: [],
                foot: ["Adrift Reef on : holderUnplaced"],
                said: ["started none on QEST-HELD-ADRIFT, which a session not listed here "
                    + "holds"] } },
        { path: "a start on another machine, on a quest a session holds, goes to that session",
            press: () => Sessions.startOn("lighthouse", "QEST-HELD-AWAY", "", {}),
            asks: ["asked who holds QEST-HELD-AWAY"],
            meant: { went: "AWAYBB", windows: 0, there: [], steers: [], foot: [],
                said: ["went to AWAYBB, which holds QEST-HELD-AWAY, and started none"] } },
        { path: "one the node would place, on a quest a parked session holds, wakes that one",
            press: () => Sessions.startOn("", "QEST-HELD-NAP", root.folder, {}),
            asks: ["asked who holds QEST-HELD-NAP"],
            meant: { went: "NAPPCC", windows: 0, there: [], steers: ["NAPPCC wake"], foot: [],
                said: ["went to NAPPCC, which holds QEST-HELD-NAP, and started none"] } },
        { path: "a start on another machine whose holder is listed nowhere starts none there",
            press: () => Sessions.startOn("lighthouse", "QEST-HELD-GONE", "", {}),
            asks: ["asked who holds QEST-HELD-GONE"],
            meant: { went: "", windows: 0, there: [], steers: [],
                foot: ["QEST-HELD-GONE on lighthouse: holderUnlisted"],
                said: ["started none on QEST-HELD-GONE, which a session not listed here holds"] } },
        { path: "a quest nobody holds starts here as it always did",
            press: () => Sessions.start("QEST-FREE", root.folder, "Free Reef"),
            asks: [`started QEST-FREE in ${root.folder}`],
            meant: { went: "", windows: 1, there: [], steers: [], foot: [],
                said: ["started a session on QEST-FREE"] } },
        { path: "and on another machine, asked of the node",
            press: () => Sessions.startOn("lighthouse", "QEST-FREE", "", {}),
            asks: ["asked who holds QEST-FREE"],
            meant: { went: "", windows: 0, there: [root.there("lighthouse", "QEST-FREE")],
                steers: [], foot: [],
                said: ["couldn't start a session on QEST-FREE: stood in"] } },
        { path: "and wherever the node places it",
            press: () => Sessions.startOn("", "QEST-FREE", root.folder, {}),
            asks: ["asked who holds QEST-FREE"],
            meant: { went: "", windows: 0, there: [root.there("", "QEST-FREE")],
                steers: [], foot: [],
                said: ["couldn't start a session on QEST-FREE: stood in"] } },
        { path: "a decider older than the ask, which fails on it, starts it as it was asked",
            press: () => Sessions.startOn("lighthouse", "QEST-OLD", "", {}),
            asks: ["asked who holds QEST-OLD"],
            meant: { went: "", windows: 0, there: [root.there("lighthouse", "QEST-OLD")],
                steers: [], foot: [],
                said: ["couldn't start a session on QEST-OLD: stood in"] } },
        { path: "one that says nothing in time starts it as it was asked",
            press: () => Sessions.startOn("lighthouse", "QEST-MUTE", "", {}),
            asks: ["asked who holds QEST-MUTE"],
            meant: { went: "", windows: 0, there: [root.there("lighthouse", "QEST-MUTE")],
                steers: [], foot: [],
                said: ["couldn't start a session on QEST-MUTE: stood in"] } },
        { path: "a start on no quest asks the decider nothing",
            press: () => Sessions.startOn("lighthouse", "", "", {}),
            meant: { went: "", windows: 0, there: [root.there("lighthouse", "")],
                steers: [], foot: [], said: ["couldn't start a session: stood in"] } }
    ]
    property int step: -1
    // What stood as the step was pressed, and when.
    property var pressed: ({})
    // What the launcher's foot was told, each by its name, the machine it
    // was said on and its why.
    property var footed: []

    function decidedOf() {
        decided.reload();
        return decided.text().split("\n").filter(line => line !== "");
    }
    // Each start the node was asked for, as the words mycelium was given.
    function startsThere() {
        started.reload();
        return started.text().split("\n").filter(line => line.includes(" start "));
    }
    // What came of the step's press: the session Go To went to since, the
    // windows opened for a pi started on a quest, the steers the node was
    // asked, what the foot was told and what the journal was, each since
    // the press; and every start asked of the node and every ask of the
    // decider up to now, each read from its stand-in's file, which is
    // looked at again until it's read.
    function seen() {
        return { went: Sessions.goneTo.at >= pressed.at ? Sessions.goneTo.address : "",
            windows: Niri.spawns.slice(pressed.spawns)
                .filter(command => command.includes(" QUEST_WORKFLOW_AUTOLOAD_ID=")).length,
            there: startsThere(),
            steers: node.steers.slice(pressed.steers),
            foot: root.footed.slice(pressed.foot),
            said: Report.said.slice(pressed.said).filter(line => root.ofAStart(line)),
            asks: decidedOf() };
    }
    // Whether the journal's `line` is a start's own: that it went to a
    // holder, started, started none or couldn't. What a Go To or a wake
    // says of itself on the way is its own cases' to hold.
    function ofAStart(line) {
        return ["went to ", "started ", "couldn't start "].some(how => line.startsWith(how));
    }
    // What the step at `at` means to have come of it, the starts asked of
    // the node and the decider's asks those of every step up to it.
    function meant(at) {
        const upTo = Array.from(steps).slice(0, at + 1);
        const all = lists => lists.reduce((so, list) => so.concat(list), []);
        return Object.assign({}, steps[at].meant, {
            there: all(upTo.map(one => one.meant.there)),
            asks: all(upTo.map(one => one.asks ?? [])) });
    }
    function press(one) {
        pressed = { at: Date.now(), spawns: Niri.spawns.length, steers: node.steers.length,
            foot: root.footed.length, said: Report.said.length };
        one.press();
    }
    function check() {
        try {
            if (step < 0) {
                // The sessions are told of before a start is pressed, as
                // a row pressed is one the launcher drew from them.
                if (!["LIVEAA", "AWAYBB"].every(address => Sessions.running
                    .some(session => session.address === address))
                    || !Sessions.parked.some(session => session.address === "NAPPCC"))
                    return;
                Sessions.decider = ["bash", Quickshell.env("SPAWN_DECIDE")];
                GoToCases.desk(Sessions, Niri, []);
                step = 0;
                press(steps[0]);
                return;
            }
            const one = steps[step];
            // Each end comes of a stand-in that answers at once, but the
            // decider that says nothing, which is waited on three seconds.
            if (!GoToCases.stepEnded(seen(), meant(step), pressed.at))
                return;
            Expect.same(one.path, seen(), meant(step));
            step += 1;
            if (step === steps.length) {
                console.log("a start on a quest a session holds goes to that session");
                Qt.exit(0);
                return;
            }
            press(steps[step]);
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    Connections {
        target: Sessions

        function onUnhosted(session, why) {
            root.footed = root.footed.concat([
                `${session.name || session.address} on ${session.machine}: ${why}`]);
        }
    }

    // The machine's node, stood in, holding one session running here that
    // its holder keeps, one running on another machine and one parked here.
    GoToNode {
        id: node

        sessions: [GoToCases.held(Sessions.machine, "s-live", "LIVEAA"),
            GoToCases.away(Sessions.machine, "s-away", "AWAYBB"),
            GoToCases.napping(Sessions.machine, "s-nap", "NAPPCC")]
    }

    // What the decider was asked, and what the realm's mycelium was, as
    // each stand-in notes it.
    FileView {
        id: decided

        path: Quickshell.env("DECIDED")
        // Every read waits, so one after a reload says what's written now.
        blockAllReads: true
    }
    FileView {
        id: started

        path: Quickshell.env("STARTED")
        blockAllReads: true
    }

    // A start ends once its decider has answered, in a process of its own,
    // so each step is looked at often rather than heard.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    // The check ends a case at a minute and says nothing of where it was,
    // so the case ends itself first, saying the step it waits at.
    Timer {
        running: true
        interval: 50000
        onTriggered: Expect.fail(`still at step ${root.step}: ${JSON.stringify(root.seen())}`)
    }
}
