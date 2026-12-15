pragma ComponentBehavior: Bound
// Presses a row's own Reopen to each of its ends where sessions are held
// and an Ostiole is installed (modules/quickshell/Sessions.qml's reopen,
// rowReopened and rowShown), with niri, the machine's node and the one
// address every ostiole answers at stood in (tests/stand-ins). The session
// is begun with no window of its own, and once the node tells of it
// running it is shown in an ostiole the address lists, asked by its name:
// the one on its cell already, else the one he used last, raised as it
// says it shows the cell or has begun to. Where his keys moved before it
// ran no ostiole is asked and one opens on it without the focus; where
// they moved while the ostiole was asked that one is left where it is. An
// ostiole that refuses, none open, an error in a list's place and an
// address that never answers each end in an ostiole opened on the cell,
// the refusal said; one that comes to run long after the press is shown
// nowhere; and with no Ostiole installed it opens in a window of its own
// as it did. It exits 0 once that holds, and otherwise 1, saying what
// didn't. The check reads what the shell wrote for the lines of each end.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // The Ostiole's entry as the launcher would read it.
    readonly property var entry: ["ostiole", "--hold"]
    // A folder that is there, for each session reopened to be found in.
    readonly property string folder: `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`
    // What the journal says of a Reopen, after what it did.
    readonly property string of: "for its row's Reopen"
    // How long an ask of the address is waited for in the step whose
    // answer never comes: long enough for the ask to reach the stand-in,
    // and far short of the twenty seconds the shell begins with.
    readonly property int shortPatience: 500
    // Longer ago than a session begun is taken as begun (Reopening.js).
    readonly property int longAgo: 6 * 60 * 1000

    // The desk: 50 and 51 each a terminal that draws an ostiole, 51's
    // used after 50's, and 52 a window of his that draws none.
    readonly property var terminals: [[50, 500, 5], [51, 600, 9], [52, 700, 20]]
    // The two ostioles that run: one on a cell in 50's terminal, one on
    // none in 51's.
    readonly property var running: [GoToCases.ostiole(9001, 500, "LATELY"),
        GoToCases.ostiole(9002, 600, "")]

    // Each ask the node was put, and the folders said gone.
    property var nodeAsked: []
    property var gone: []
    // What niri, the journal and the address had been told as the step
    // was pressed, and whether the node has told of its session since.
    property var pressed: ({ acts: 0, spawns: 0, said: 0, shows: 0, at: 0, told: false })

    function find(address) {
        return Sessions.running.find(session => session.address === address);
    }
    // A program begun, said by what it opens.
    function opens(spawned) {
        const on = /ostiole --hold -- ([0-9A-Z]+)$/.exec(spawned);
        if (on === null)
            return spawned.includes("pi-session") ? "a window of its own" : spawned;
        return `an ostiole on ${on[1]}`
            + (spawned.startsWith("env -u XDG_ACTIVATION_TOKEN ") ? " without the focus" : "");
    }
    // What came of the last press: the windows raised, the programs
    // begun, the journal's lines, the shows the address was asked, and
    // the sessions still due an ostiole.
    function came() {
        return { raised: Niri.acts.slice(pressed.acts).filter(act => act.FocusWindow)
                .map(act => act.FocusWindow.id),
            begun: Niri.spawns.slice(pressed.spawns).map(root.opens),
            said: Report.said.slice(pressed.said), shows: at.shows.slice(pressed.shows),
            due: Object.keys(Sessions.rowsDue) };
    }
    function resumed(id) {
        return `resumed session ${id} without a window`;
    }
    // Each record the node tells is stamped past its last, as the node
    // stamps what it tells: one with no stamp is taken as told before.
    property int stamped: 0
    function tells(id, address) {
        stamped += 1;
        node.tell({ changed: [Object.assign(GoToCases.held(Sessions.machine, id, address),
            { told: String(stamped).padStart(16, "0") })] });
    }

    // Each Reopen in turn: `sets` lays what it stands on, `then` runs
    // once the session is due an ostiole and before the node tells of it
    // running, `unpressed` says the step only lets something go, and
    // `meant` is what came of the last press once the step has ended.
    readonly property var steps: [
        { path: "a row reopened with two ostioles open, neither on its cell",
            id: "s-one", address: "ROWONE",
            meant: () => ({ raised: [51], begun: [], said: [root.resumed("s-one"),
                `showed ROWONE in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["ROWONE window:9002"], due: [] }) },
        { path: "one whose cell an ostiole used before the other is on already",
            id: "s-lately", address: "LATELY",
            meant: () => ({ raised: [50], begun: [], said: [root.resumed("s-lately"),
                `showed LATELY in the ostiole in window 50 and raised it, ${root.of}`],
                shows: ["LATELY window:9001"], due: [] }) },
        { path: "one the ostiole has only begun to open",
            id: "s-two", address: "ROWTWO",
            sets: () => {
                at.showing = "opening";
            },
            meant: () => ({ raised: [51], begun: [], said: [root.resumed("s-two"),
                `began to show ROWTWO in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["ROWTWO window:9002"], due: [] }),
            clears: () => {
                at.showing = "shown";
            } },
        { path: "one whose pi ran after his keys had moved",
            id: "s-moved", address: "ROWMOVED",
            then: () => GoToCases.keys(Niri, 52, 52),
            meant: () => ({ raised: [], begun: ["an ostiole on ROWMOVED without the focus"],
                said: [root.resumed("s-moved"), "opened an ostiole on ROWMOVED, held here, "
                    + "left where it opened: the focus moved since the press"],
                shows: [], due: [] }),
            clears: () => GoToCases.keys(Niri, null, null) },
        { path: "one whose ostioles are slow to be listed",
            id: "s-slow", address: "ROWSLOW",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-slow")], shows: [],
                due: [] }) },
        { path: "its ostioles listed, the one asked slow to show it", unpressed: true,
            sets: () => at.answers(),
            ended: () => at.kept.some(one => one.show !== undefined),
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-slow")],
                shows: ["ROWSLOW window:9002"], due: [] }) },
        { path: "its show answered after his keys had moved", unpressed: true,
            sets: () => {
                GoToCases.keys(Niri, 52, 52);
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-slow"),
                `showed ROWSLOW in the ostiole in window 51 and left it where it is, ${root.of}`
                + ": the focus moved since the press"],
                shows: ["ROWSLOW window:9002"], due: [] }),
            clears: () => GoToCases.keys(Niri, null, null) },
        { path: "another whose ostioles are slow to be listed",
            id: "s-listing", address: "ROWLISTING",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-listing")], shows: [],
                due: [] }) },
        { path: "its ostioles listed after his keys had moved", unpressed: true,
            sets: () => {
                GoToCases.keys(Niri, 52, 52);
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWLISTING without the focus"],
                said: [root.resumed("s-listing"), "opened an ostiole on ROWLISTING, held here, "
                    + "left where it opened: the focus moved since the press"],
                shows: [], due: [] }),
            clears: () => GoToCases.keys(Niri, null, null) },
        { path: "one the ostiole asked refuses",
            id: "s-refused", address: "ROWREFUSED",
            sets: () => {
                at.showing = "no-cell";
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWREFUSED"],
                said: [root.resumed("s-refused"), `showed ROWREFUSED in no ostiole, ${root.of}: `
                    + "the ostiole of process 9002 said no-cell",
                    "opened an ostiole on ROWREFUSED, held here"],
                shows: ["ROWREFUSED window:9002"], due: [] }),
            clears: () => {
                at.showing = "shown";
            } },
        { path: "one with an error in the list's place",
            id: "s-error", address: "ROWERROR",
            sets: () => {
                at.refuses = "unknown-kind";
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWERROR"],
                said: [root.resumed("s-error"), `showed ROWERROR in no ostiole, ${root.of}: `
                    + "those open were not listed, the address saying unknown-kind",
                    "opened an ostiole on ROWERROR, held here"], shows: [], due: [] }),
            clears: () => {
                at.refuses = "";
            } },
        { path: "one where the address never answers",
            id: "s-mute", address: "ROWMUTE",
            sets: () => {
                Sessions.ostiolePatience = root.shortPatience;
                at.keeps = true;
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWMUTE"],
                said: [root.resumed("s-mute"), `showed ROWMUTE in no ostiole, ${root.of}: `
                    + "those open were never listed",
                    "opened an ostiole on ROWMUTE, held here"], shows: [], due: [] }),
            clears: () => {
                at.keeps = false;
                at.answers();
            } },
        // Asked all the same, the address would be waited out and the
        // session said shown in no ostiole for want of a list.
        { path: "one whose pi ran after his keys had moved, the address not answering",
            id: "s-away", address: "ROWAWAY",
            sets: () => {
                at.keeps = true;
            },
            then: () => GoToCases.keys(Niri, 52, 52),
            meant: () => ({ raised: [], begun: ["an ostiole on ROWAWAY without the focus"],
                said: [root.resumed("s-away"), "opened an ostiole on ROWAWAY, held here, "
                    + "left where it opened: the focus moved since the press"],
                shows: [], due: [] }),
            clears: () => {
                GoToCases.keys(Niri, null, null);
                at.keeps = false;
                at.answers();
            } },
        { path: "one with no ostiole open",
            id: "s-none", address: "ROWNONE",
            sets: () => {
                at.windows = [];
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWNONE"],
                said: [root.resumed("s-none"), "opened an ostiole on ROWNONE, held here"],
                shows: [], due: [] }),
            clears: () => {
                at.windows = root.running;
            } },
        // Its pi says it runs long after the press: no window comes of
        // it by the shell's own hand.
        { path: "one that comes to run long after the press",
            id: "s-late", address: "ROWLATE",
            then: () => {
                Sessions.rowsDue = Object.assign(Object.create(null), { "s-late":
                    Object.assign({}, Sessions.rowsDue["s-late"],
                        { at: Date.now() - root.longAgo }) });
            },
            ended: () => root.find("ROWLATE") !== undefined,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-late")], shows: [],
                due: [] }) },
        { path: "one reopened with no Ostiole installed",
            id: "s-plain", address: "",
            sets: () => {
                Sessions.portalWords = [];
            },
            meant: () => ({ raised: [], begun: ["a window of its own"],
                said: ["resumed session s-plain", "joined session s-plain held as h-row"],
                shows: [], due: [] }) }
    ]
    property int step: -1

    // What the one address answers a show, read last, so a shell that
    // asks the address nothing is said by what its press did and not by a
    // reader it lacks.
    function reads() {
        Expect.same("a show is taken only where its answer says shown or opening",
            [{ shown: { state: "shown" } }, { shown: { state: "opening" } },
                { shown: { state: "closed" } }, { error: { code: "too-slow" } },
                { error: { code: "Not a code\n" } }, null, undefined, {}]
                .map(one => Ostioles.shown(one)).map(one => `${one.state}|${one.refused}`),
            ["shown|", "opening|", "|no word", "|too-slow", "|no word", "|no answer",
                "|no answer", "|no word"]);
    }

    function begin(one) {
        (one.sets ?? (() => {}))();
        if (one.unpressed === true) {
            // What the last press came to is still read from that press;
            // only the step's own wait begins now.
            pressed = Object.assign({}, pressed, { at: Date.now() });
            return;
        }
        pressed = { acts: Niri.acts.length, spawns: Niri.spawns.length,
            said: Report.said.length, shows: at.shows.length, at: Date.now(),
            told: one.address === "" };
        Sessions.reopen({ id: one.id, cwd: root.folder },
            folder => root.gone = root.gone.concat([folder]));
    }
    function check() {
        try {
            if (step < 0) {
                // The shell's sessions begin as they are first named, so
                // they are named before the node and the address are
                // waited for: it is they that connect to each.
                Sessions.portalWords = entry;
                if (node.watch === null || at.greeted === 0)
                    return;
                Sessions.asksNode = (command, then) => {
                    root.nodeAsked = root.nodeAsked.concat([command.join(" ")]);
                    then(command.includes("start")
                        ? JSON.stringify({ Ok: { Started: { held: "h-row" } } }) : "");
                };
                GoToCases.desk(Sessions, Niri, terminals);
                at.windows = running;
                step = 0;
                begin(steps[0]);
                return;
            }
            const one = steps[step];
            // The node tells of the session running once it is due an
            // ostiole, as its pi would say so after it was begun.
            if (!pressed.told && Sessions.rowsDue[one.id] !== undefined) {
                pressed = Object.assign({}, pressed, { told: true });
                (one.then ?? (() => {}))();
                tells(one.id, one.address);
            }
            const ended = one.ended ? pressed.told && one.ended()
                : JSON.stringify(came()) === JSON.stringify(one.meant());
            // Every end here comes of a stand-in that answers at once or
            // of the patience a step set short.
            if (!ended && Date.now() - pressed.at < 10000)
                return;
            Expect.same(one.path, came(), one.meant());
            (one.clears ?? (() => {}))();
            step += 1;
            if (step === steps.length) {
                Expect.same("no folder was said gone", root.gone, []);
                reads();
                console.log("a row's reopen is shown in an ostiole");
                Qt.exit(0);
                return;
            }
            begin(steps[step]);
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The machine's node, stood in, telling of each session as it runs.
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
        onTriggered: root.check()
    }
}
