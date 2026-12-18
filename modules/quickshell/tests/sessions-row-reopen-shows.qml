pragma ComponentBehavior: Bound
// Presses a row's own Reopen to each of its ends where sessions are held
// and an Ostiole is installed (modules/quickshell/Sessions.qml's reopen,
// rowReopened and rowShown), with niri, the machine's node and the one
// address every ostiole answers at stood in (tests/stand-ins). The session
// is begun with no window of its own, and once the node tells of it
// running it is shown in an ostiole the address lists, asked by its name:
// the one on its cell already, else the one he used last, raised as it
// says it shows the cell or has begun to. Where his keys moved before it
// ran none is turned or raised: the list is read all the same, one on
// the cell already is left where it is, a window of the session's own is
// left unraised, and else one opens on the cell without the focus; where
// they moved while the ostiole was asked that one is left where it is. His
// keys are read as he presses, so a move before the session's folder is
// found counts; one typed in or begun since the press is never turned or
// raised over, since the list says so though the focus stayed; and a key
// of his come since the press in a window that is no ostiole counts the
// same, by the shell's own word of his keys, read again as a show is
// answered. Each such end is said for the journal with its reason. An
// ostiole that refuses, none open, an error in a list's place and an
// address that never answers each end in an ostiole opened on the cell,
// the refusal said; one that comes to run long after the press is shown
// nowhere, as is one that never does, by a clock of the shell's own, and
// one nothing came to begin is let go at once; an address that drops the
// shell is waited for, said, and asked again as it greets, and with
// nothing there, whether it went as an ostiole was asked to show the cell
// or stands away as he presses, by no name or by one that takes no
// connection, an ostiole opens on the cell saying so, until the address
// is back at its name; two due at once are each
// shown as it comes to run, and one told of with no address waits for
// it; and with no Ostiole installed it opens in a window of its own
// as it did. A session he starts on a quest, his words carried to a new
// one and a closed one resumed take the same road, the first two under
// an id the shell mints, each saying which act it was for; words told
// to a program of its own still open a window. It exits 0 once that
// holds, and otherwise 1, saying what didn't. The check reads what the
// shell wrote for the lines of each end. A start and his words leave
// their pi the word that he chose its realm where one realm is linked,
// and none where it is begun in a resume's place; where two are, only
// one whose row showed the realm it starts in, as his press says. Long
// because its cases are steps of one run over the one stood-in node and
// desk, each standing on what the step before left.
import qs
import Quickshell
import Quickshell.Io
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
    // Why one is shown in no ostiole, or left where it is: his keys
    // moved, or the list says an ostiole was used since he pressed.
    readonly property string moved: "the focus moved since the press"
    readonly property string typed: "an ostiole was typed in or begun since the press"
    readonly property string keyed: "his keys or pointer were used since the press"
    // Why one opens on its cell with the address away.
    readonly property string away: "nothing answers at the one address"
    // The patience the shell began with, put back after a step set it
    // short.
    property int fullPatience: 0
    property int fullSweep: 0
    // How often the shell looks for one due that never came to run, in
    // the step that waits for that: far short of the shell's own.
    readonly property int shortSweep: 200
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
    // Each session that was ever due an ostiole, heard as the shell
    // sets them: a step that ends in nothing waits on it for its press
    // to have been read.
    property var everDue: []
    Connections {
        target: Sessions
        function onRowsDueChanged() {
            const fresh = Object.keys(Sessions.rowsDue).filter(id => !root.everDue.includes(id));
            if (fresh.length > 0)
                root.everDue = root.everDue.concat(fresh);
        }
    }
    // What niri, the journal and the address had been told as the step
    // was pressed, and whether the node has told of its session since.
    property var pressed: ({ acts: 0, spawns: 0, said: 0, shows: 0, node: 0, at: 0,
        told: false })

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
    // the sessions still due an ostiole. A raise's line is read without
    // its count of how long his keys were still, and with any other
    // word of them whole, so one raised on another fails its step.
    readonly property var longStill: /: his keys still since \d+ ms before the press$/
    function came() {
        return { raised: Niri.acts.slice(pressed.acts).filter(act => act.FocusWindow)
                .map(act => act.FocusWindow.id),
            begun: Niri.spawns.slice(pressed.spawns).map(root.opens),
            said: Report.said.slice(pressed.said).map(line => line.replace(longStill, "")),
            shows: at.shows.slice(pressed.shows), due: Object.keys(Sessions.rowsDue) };
    }
    function resumed(id) {
        return `resumed session ${id} without a window`;
    }
    function unsaved(id) {
        return `started unsaved session ${id} without a window`;
    }
    // The journal's line for one shown in no ostiole, and the one for
    // the ostiole opened on it without the focus.
    function inNone(address, why) {
        return `showed ${address} in no ostiole, ${root.of}: ${why}`;
    }
    function behind(address, why) {
        return `opened an ostiole on ${address}, held here, left where it opened: ${why}`;
    }
    // What came of one the address was away for: said shown in none,
    // with why, after `first`, and an ostiole opened on its cell.
    function openedAway(first, address, shows) {
        return { raised: [], begun: [`an ostiole on ${address}`],
            said: first.concat([root.inNone(address, root.away),
                `opened an ostiole on ${address}, held here`]), shows, due: [] };
    }
    function waitsFor(address) {
        return `waits to show ${address}, ${root.of}: the one address is not answering`;
    }
    // The ostioles that run, the one at `nth` used in the second after
    // this one, as the address says it: floored to the second.
    function usedNow(nth, address) {
        return root.running.map((one, each) => each !== nth ? one
            : Object.assign(GoToCases.ostiole(one.process, one.terminal, address),
                { touched: Math.floor(Date.now() / 1000) * 1000 + 1000 }));
    }
    function reopens(id) {
        Sessions.reopen({ id, cwd: root.folder },
            folder => root.gone = root.gone.concat([folder]));
    }
    // What the node was asked to start since the last press, after the
    // words that place it: the program, and what it is begun with.
    function begunWith() {
        return root.begunFrom(" -- ").map(asked => asked.slice(4));
    }
    // The same, from `word` on.
    function begunFrom(word) {
        return root.nodeAsked.slice(root.pressed.node)
            .filter(asked => asked.includes(" start "))
            .map(asked => asked.slice(asked.indexOf(word)));
    }
    // What came of a session begun as `id`, said for `act`, once it was
    // shown in the ostiole he used last and that was raised.
    function raisedFor(first, address, act) {
        return { raised: [51], begun: [], said: [first,
            `showed ${address} in the ostiole in window 51 and raised it, for ${act}`],
            shows: [`${address} window:9002`], due: [] };
    }
    // Each record the node tells is stamped past its last, as the node
    // stamps what it tells: one with no stamp is taken as told before.
    // Its pi is said begun at `started` where a step lays that.
    property int stamped: 0
    function tells(id, address, more, started) {
        stamped += 1;
        const one = GoToCases.held(Sessions.machine, id, address);
        one.presence.owner = started === undefined ? one.presence.owner : { startedAt: started };
        node.tell({ changed: [Object.assign(one, more ?? {},
            { told: String(stamped).padStart(16, "0") })] });
    }
    // Lays the press of the one due as `id` as made five seconds ago, so
    // no clock is waited on for a key that comes now to read as since
    // it; and his keys as heard of and long still, as each such step ends.
    function pressedAgo(id) {
        Sessions.rowsDue = Object.assign(Object.create(null), Sessions.rowsDue, { [id]:
            Object.assign({}, Sessions.rowsDue[id], { at: Date.now() - 5000 }) });
    }
    function keysStill() {
        Sessions.keysInUse = false;
        Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
    }

    // Each Reopen in turn: `sets` lays what it stands on, `then` runs
    // once the session is due an ostiole and before the node tells of it
    // running, `unpressed` says the step only lets something go, and
    // `meant` is what came of the last press once the step has ended.
    // One with a `press` of its own presses that in a Reopen's place;
    // with no `id` its session is the one the shell minted, which
    // `meant` and `also`, a thing more it holds, are given.
    readonly property var steps: [
        // Its pi began long before the press, as one a hold resumes did:
        // only a start, and his words, are held to a pi begun since.
        { path: "a row reopened, its pi begun long before, two ostioles open, neither on its cell",
            id: "s-one", address: "ROWONE", started: 1,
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
                said: [root.resumed("s-moved"), root.inNone("ROWMOVED", root.moved),
                    root.behind("ROWMOVED", root.moved)],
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
                said: [root.resumed("s-listing"), root.inNone("ROWLISTING", root.moved),
                    root.behind("ROWLISTING", root.moved)],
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
                root.fullPatience = Sessions.ostiolePatience;
                Sessions.ostiolePatience = root.shortPatience;
                at.keeps = true;
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWMUTE"],
                said: [root.resumed("s-mute"), `showed ROWMUTE in no ostiole, ${root.of}: `
                    + "those open were never listed",
                    "opened an ostiole on ROWMUTE, held here"], shows: [], due: [] }),
            clears: () => {
                Sessions.ostiolePatience = root.fullPatience;
                at.keeps = false;
                at.answers();
            } },
        // The list is asked whatever his keys did, since it says whether
        // one is on the cell already: with no answer one opens on it
        // once the ask's patience ends, without the focus still.
        { path: "one whose pi ran after his keys had moved, the address not answering",
            id: "s-away", address: "ROWAWAY",
            sets: () => {
                root.fullPatience = Sessions.ostiolePatience;
                Sessions.ostiolePatience = root.shortPatience;
                at.keeps = true;
            },
            then: () => GoToCases.keys(Niri, 52, 52),
            meant: () => ({ raised: [], begun: ["an ostiole on ROWAWAY without the focus"],
                said: [root.resumed("s-away"),
                    root.inNone("ROWAWAY", "those open were never listed"),
                    root.behind("ROWAWAY", root.moved)],
                shows: [], due: [] }),
            clears: () => {
                Sessions.ostiolePatience = root.fullPatience;
                GoToCases.keys(Niri, null, null);
                at.keeps = false;
                at.answers();
            } },
        // Read before the list, his keys moved opened a second ostiole
        // beside one that showed the cell already.
        { path: "one an ostiole is on already, his keys moved before its pi ran",
            id: "s-ahead", address: "ROWAHEAD",
            then: () => {
                at.windows = [GoToCases.ostiole(9001, 500, "ROWAHEAD"), root.running[1]];
                GoToCases.keys(Niri, 52, 52);
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-ahead"),
                "found ROWAHEAD in the ostiole in window 50 and left it where it is, "
                + `${root.of}: ${root.moved}`], shows: [], due: [] }),
            clears: () => {
                GoToCases.keys(Niri, null, null);
                at.windows = root.running;
            } },
        // Its own window is raised by Go To's hand whatever his keys
        // did, so with his keys moved it is left where it is.
        { path: "one come to a window of its own, his keys moved before its pi ran",
            id: "s-own", address: "ROWOWN", untold: true,
            then: () => {
                GoToCases.keys(Niri, 52, 52);
                root.tells("s-own", "ROWOWN",
                    { window: { terminal: "kitty", within: "unix:/run/own", id: 3 } });
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-own"),
                "found ROWOWN in a window of its own and left it where it is, "
                + `${root.of}: ${root.moved}`], shows: [], due: [] }),
            clears: () => GoToCases.keys(Niri, null, null) },
        // His keys stayed in a window that is no ostiole, so neither the
        // focus nor the list tells of them: the shell's own word of his
        // keys does (a council, 2026-12-15).
        { path: "one whose pi ran after a key of his came in a window that is no ostiole",
            id: "s-keyed", address: "ROWKEYED",
            then: () => {
                root.pressedAgo("s-keyed");
                Sessions.keysInUse = true;
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWKEYED without the focus"],
                said: [root.resumed("s-keyed"), root.inNone("ROWKEYED", root.keyed),
                    root.behind("ROWKEYED", root.keyed)],
                shows: [], due: [] }),
            clears: root.keysStill },
        { path: "one more whose ostioles are slow to be listed",
            id: "s-showing", address: "ROWSHOWING",
            sets: () => {
                at.keeps = true;
            },
            then: () => root.pressedAgo("s-showing"),
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-showing")],
                shows: [], due: [] }) },
        { path: "its ostioles listed, the one asked to show it slow too", unpressed: true,
            sets: () => at.answers(),
            ended: () => at.kept.some(one => one.show !== undefined),
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-showing")],
                shows: ["ROWSHOWING window:9002"], due: [] }) },
        // Read once from the list, a key that came while the show was
        // out was raised over.
        { path: "its show answered after a key of his came", unpressed: true,
            sets: () => {
                Sessions.keysInUse = true;
                at.keeps = false;
                at.answers();
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-showing"),
                `showed ROWSHOWING in the ostiole in window 51 and left it where it is, ${root.of}`
                + `: ${root.keyed}`], shows: ["ROWSHOWING window:9002"], due: [] }),
            clears: root.keysStill },
        { path: "one with no ostiole open",
            id: "s-none", address: "ROWNONE",
            sets: () => {
                at.windows = [];
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWNONE"],
                said: [root.resumed("s-none"),
                    root.inNone("ROWNONE", "none is open that the desk can tell"),
                    "opened an ostiole on ROWNONE, held here"],
                shows: [], due: [] }),
            clears: () => {
                at.windows = root.running;
            } },
        // He doesn't want his typing to stop anything, nor anything to
        // stop his typing (Joel, 2026-12-14): the focus stayed where it
        // was, so only the list says he used the ostiole since.
        { path: "one whose pi ran after he typed in the ostiole he used last",
            id: "s-typed", address: "ROWTYPED",
            then: () => {
                at.windows = root.usedNow(1, "");
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWTYPED without the focus"],
                said: [root.resumed("s-typed"), root.inNone("ROWTYPED", root.typed),
                    root.behind("ROWTYPED", root.typed)],
                shows: [], due: [] }),
            clears: () => {
                at.windows = root.running;
            } },
        // No second ostiole opens on a cell one shows already.
        { path: "one an ostiole typed in since the press is on already",
            id: "s-kept", address: "ROWKEPT",
            then: () => {
                at.windows = root.usedNow(0, "ROWKEPT");
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-kept"),
                "found ROWKEPT in the ostiole in window 50 and left it where it is, "
                + `${root.of}: ${root.typed}`], shows: [], due: [] }),
            clears: () => {
                at.windows = root.running;
            } },
        // His keys are read as he presses: read once its folder was
        // found, a move in between passed for where he pressed.
        { path: "one whose press his keys moved straight after",
            id: "s-early", address: "ROWEARLY",
            press: () => {
                root.reopens("s-early");
                GoToCases.keys(Niri, 52, 52);
            },
            meant: () => ({ raised: [], begun: ["an ostiole on ROWEARLY without the focus"],
                said: [root.resumed("s-early"), root.inNone("ROWEARLY", root.moved),
                    root.behind("ROWEARLY", root.moved)],
                shows: [], due: [] }),
            clears: () => GoToCases.keys(Niri, null, null) },
        // Two pressed before either runs, told of in the other order.
        { path: "two reopened together, the second running first",
            id: "s-pair", address: "PAIRONE", dues: 2,
            press: () => {
                root.reopens("s-pair");
                root.reopens("s-twin");
            },
            then: () => root.tells("s-twin", "PAIRTWO"),
            meant: () => ({ raised: [51, 51], begun: [],
                said: [root.resumed("s-pair"), root.resumed("s-twin"),
                    `showed PAIRTWO in the ostiole in window 51 and raised it, ${root.of}`,
                    `showed PAIRONE in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["PAIRTWO window:9002", "PAIRONE window:9002"], due: [] }) },
        { path: "one told of running before it says its address",
            id: "s-quiet", address: "ROWQUIET",
            then: () => {
                root.tells("s-quiet", "");
                Expect.same("one that runs with no address said stays due an ostiole",
                    Object.keys(Sessions.rowsDue), ["s-quiet"]);
            },
            meant: () => ({ raised: [51], begun: [], said: [root.resumed("s-quiet"),
                `showed ROWQUIET in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["ROWQUIET window:9002"], due: [] }) },
        // Listed, as it is asked, as one nothing here may begin: no pi
        // comes of it, so it is due nothing from then, said.
        { path: "one nothing came to begin",
            id: "s-unbegun", address: "",
            sets: () => {
                Sessions.reopenEntry = id => ({ id, returning: { by: "nothing" } });
            },
            // What it ends in is what stood before its press, so it ends
            // only once it was due and is due no more: ended at the first
            // look, before the folder's look had answered, the entry put
            // back below let the next step begin it (a council,
            // 2026-12-15).
            ended: () => root.everDue.includes("s-unbegun")
                && Sessions.rowsDue["s-unbegun"] === undefined,
            meant: () => ({ raised: [], begun: [], said: [], shows: [], due: [] }),
            clears: () => {
                Sessions.reopenEntry = id => Sessions.toReopen.find(each => each.id === id);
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
        // Its pi never says it runs: nothing the node tells lets it go,
        // so the shell looks by a clock of its own.
        { path: "one that never comes to run",
            id: "s-never", address: "ROWNEVER", untold: true,
            sets: () => {
                root.fullSweep = Sessions.rowsSwept;
                Sessions.rowsSwept = root.shortSweep;
            },
            then: () => {
                Sessions.rowsDue = Object.assign(Object.create(null), { "s-never":
                    Object.assign({}, Sessions.rowsDue["s-never"],
                        { at: Date.now() - root.longAgo }) });
            },
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-never")], shows: [],
                due: [] }),
            clears: () => {
                Sessions.rowsSwept = root.fullSweep;
            } },
        // He asked that the launcher bring things up in an ostiole and
        // not a new window (Joel, 2026-12-14): a start, his words to a
        // new session and a resume are begun and shown as a Reopen is.
        { path: "a session started on a quest", address: "STARTED",
            press: () => Sessions.start("QEST-KEEL", root.folder, "Keel"),
            meant: id => root.raisedFor(root.unsaved(id), "STARTED", "his start of a session"),
            also: id => Expect.same("a start loads its quest under the id minted",
                root.begunWith(),
                [`env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL pi --session-id ${id}`]) },
        { path: "one started on no quest, no folder named", address: "BARE",
            press: () => Sessions.start("", "", ""),
            meant: id => root.raisedFor(root.unsaved(id), "BARE", "his start of a session"),
            also: id => Expect.same("one with no folder named is begun in his home, on no quest",
                root.begunFrom("--folder"),
                [`--folder ${Sessions.home} -- pi --session-id ${id}`]) },
        { path: "his words carried to a new session", address: "CARRIED",
            press: () => Sessions.tell("carry this on", root.folder),
            meant: id => root.raisedFor(root.unsaved(id), "CARRIED",
                "his words to a new session"),
            also: id => Expect.same("the words go as the new session's first", root.begunWith(),
                [`pi --session-id ${id} -- carry this on`]) },
        // Where one realm is linked, a press of his could have meant no
        // other, so the pi it begins is left the word that he chose its
        // realm (2Y6FKC, 2026-12-17 [aed2007a]); the steps above, where
        // the shell is told no count, leave none.
        { path: "a session started where one realm is linked", address: "CHOSEN",
            sets: () => {
                Sessions.realmsLinked = 1;
            },
            press: () => Sessions.start("QEST-KEEL", root.folder, "Keel"),
            meant: id => root.raisedFor(root.unsaved(id), "CHOSEN", "his start of a session"),
            also: id => Expect.same("a start of his says he chose its realm where one is linked",
                root.begunWith(), ["env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL "
                    + `PI_REALM_CHOSEN_BY=launcher pi --session-id ${id}`]) },
        { path: "his words carried to a new session where one realm is linked",
            address: "CHOSENTOLD",
            press: () => Sessions.tell("carry this on", root.folder),
            meant: id => root.raisedFor(root.unsaved(id), "CHOSENTOLD",
                "his words to a new session"),
            also: id => Expect.same("his words to a new session say he chose its realm too",
                root.begunWith(),
                [`env PI_REALM_CHOSEN_BY=launcher pi --session-id ${id} -- carry this on`]) },
        // One begun afresh in a resume's place came by no start of his.
        { path: "one resumed whose session file is gone, where one realm is linked",
            address: "UNCHOSEN",
            press: () => Sessions.resume("s-astray", "QEST-KEEL", root.folder,
                folder => root.gone = root.gone.concat([folder])),
            meant: id => root.raisedFor(root.unsaved(id), "UNCHOSEN", "his start of a session"),
            also: id => Expect.same("one begun in a resume's place says nothing of its realm",
                root.begunWith(),
                [`env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL pi --session-id ${id}`]) },
        // With two linked, a row that draws no realm's name is no choice
        // of one.
        { path: "a session started where two realms are linked", address: "EITHER",
            sets: () => {
                Sessions.realmsLinked = 2;
            },
            press: () => Sessions.start("QEST-KEEL", root.folder, "Keel"),
            meant: id => root.raisedFor(root.unsaved(id), "EITHER", "his start of a session"),
            also: id => Expect.same("a start says nothing of its realm where two are linked",
                root.begunWith(),
                [`env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL pi --session-id ${id}`]) },
        // So with two linked a start's row draws the realm it starts in,
        // first in its note, and the row his Return took hands the start
        // what it showed: only where that is the realm the start goes
        // into is its pi left the word (Y2YBTS, 2026-12-17 [0b50cc34]).
        // Started as a machine's row starts one, on this machine.
        { path: "a session started where two are linked, by a row that showed its realm",
            address: "DREW",
            press: () => Sessions.startOn(Sessions.machine, "QEST-KEEL", root.folder,
                { press: { noted: "harbour \u00b7 this machine" } }),
            meant: id => root.raisedFor(root.unsaved(id), "DREW", "his start of a session"),
            also: id => Expect.same("a start whose row showed its realm says he chose it",
                root.begunWith(), ["env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL "
                    + `PI_REALM_CHOSEN_BY=launcher pi --session-id ${id}`]) },
        { path: "his words carried to a new session, by a row that showed its realm",
            address: "DREWTOLD",
            press: () => Sessions.tell("carry this on", root.folder, "", { noted: "harbour" }),
            meant: id => root.raisedFor(root.unsaved(id), "DREWTOLD",
                "his words to a new session"),
            also: id => Expect.same("his words by a row that showed its realm say he chose it",
                root.begunWith(),
                [`env PI_REALM_CHOSEN_BY=launcher pi --session-id ${id} -- carry this on`]) },
        // A realm that gave way for want of room was drawn by no row.
        { path: "a session started where two are linked, by a row whose realm gave way",
            address: "GAVEWAY",
            press: () => Sessions.start("QEST-KEEL", root.folder, "Keel", { noted: "" }),
            meant: id => root.raisedFor(root.unsaved(id), "GAVEWAY", "his start of a session"),
            also: id => {
                Expect.same("a start whose row's realm gave way says nothing of its realm",
                    root.begunWith(),
                    [`env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL pi --session-id ${id}`]);
                root.realmsDrawn();
            },
            clears: () => {
                Sessions.realmsLinked = 0;
            } },
        // Only the machine's pi can be begun under an id minted here.
        { path: "words told to a program of its own", address: "",
            press: () => Sessions.tell("/sign-in", root.folder, "another"),
            meant: () => ({ raised: [], begun: ["a window of its own"], said: [], shows: [],
                due: [] }) },
        // Nor is a resume held to it: its pi may be one a hold ran on.
        { path: "a closed one resumed where it left off, its pi begun long before",
            id: "s-resumed", address: "RESUMED", started: 1,
            press: () => Sessions.resume("s-resumed", "QEST-KEEL", root.folder,
                folder => root.gone = root.gone.concat([folder])),
            meant: () => root.raisedFor(root.resumed("s-resumed"), "RESUMED",
                "his reopening of it") },
        { path: "one resumed whose session file is gone", address: "AFRESH",
            press: () => Sessions.resume("s-lost", "QEST-KEEL", root.folder,
                folder => root.gone = root.gone.concat([folder])),
            meant: id => root.raisedFor(root.unsaved(id), "AFRESH", "his start of a session"),
            also: id => Expect.same("it starts afresh on its quest, in the folder given",
                root.begunFrom("--folder"), [`--folder ${root.folder} -- env `
                    + `QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL pi --session-id ${id}`]) },
        { path: "one whose address is slow to list its ostioles, and then drops the shell",
            id: "s-dropped", address: "ROWDROPPED",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-dropped")], shows: [],
                due: [] }) },
        // The address stays, as his does through a daemon starting again:
        // the ask it dropped is asked again as it greets.
        { path: "the address greeting again, its ostioles listed then", unpressed: true,
            sets: () => {
                at.keeps = false;
                at.drops();
            },
            meant: () => ({ raised: [51], begun: [], said: [root.resumed("s-dropped"),
                root.waitsFor("ROWDROPPED"),
                `showed ROWDROPPED in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["ROWDROPPED window:9002"], due: [] }) },
        { path: "one whose address is slow to list its ostioles, and then goes",
            id: "s-gone", address: "ROWGONE",
            sets: () => {
                at.keeps = true;
            },
            ended: () => at.kept.length > 0,
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-gone")], shows: [],
                due: [] }) },
        { path: "its ostioles listed, the one asked to show it slow", unpressed: true,
            sets: () => at.answers(),
            ended: () => at.kept.some(one => one.show !== undefined),
            meant: () => ({ raised: [], begun: [], said: [root.resumed("s-gone")],
                shows: ["ROWGONE window:9002"], due: [] }) },
        // Said as the ostiole's own refusal, nothing told his journal
        // that the address went under the show.
        { path: "the address gone for good as its ostiole was asked to show it",
            unpressed: true,
            sets: () => {
                at.keeps = false;
                at.drops();
                at.active = false;
            },
            meant: () => root.openedAway([root.resumed("s-gone"), root.waitsFor("ROWGONE")],
                "ROWGONE", ["ROWGONE window:9002"]) },
        { path: "one reopened with nothing at the address, as the shell has found",
            id: "s-absent", address: "ROWABSENT",
            meant: () => root.openedAway([root.resumed("s-absent")], "ROWABSENT", []) },
        // A name with nothing listening behind it is nothing there too,
        // and no daemon on its way: waited for, the row's session was
        // shown nowhere until the wait for a list had ended.
        { path: "one reopened with a name at the address that takes no connection",
            id: "s-refusing", address: "ROWREFUSING",
            sets: () => left.setText("nothing listens here\n"),
            saw: () => Object.assign(root.came(), { name: GoToCases.nameRead(name) }),
            meant: () => Object.assign(root.openedAway([root.resumed("s-refusing")],
                "ROWREFUSING", []), { name: "nothing listens here" }) },
        { path: "one reopened once the address is back at its name",
            id: "s-back", address: "ROWBACK",
            sets: () => {
                at.active = true;
            },
            meant: () => ({ raised: [51], begun: [], said: [root.resumed("s-back"),
                `showed ROWBACK in the ostiole in window 51 and raised it, ${root.of}`],
                shows: ["ROWBACK window:9002"], due: [] }) },
        { path: "one reopened with no Ostiole installed",
            id: "s-plain", address: "",
            sets: () => {
                Sessions.portalWords = [];
            },
            meant: () => ({ raised: [], begun: ["a window of its own"],
                said: ["resumed session s-plain", "joined session s-plain held as s-plain"],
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
        // A press at 5,400 ms: a touch in its own second may have come
        // before it, so only one in a later second is since.
        Expect.same("an ostiole is used since a press only by a touch in a later second",
            [[{ kind: "window", touched: 5000 }], [{ kind: "window", touched: 6000 }],
                [{ kind: "window", touched: 4000 }, { kind: "window", touched: 7000 }],
                [{ kind: "cell", touched: 6000 }], [{ kind: "window", touched: "6000" }],
                [], null].map(records => Ostioles.usedSince(records, 5400)),
            [false, true, true, false, false, false, false]);
    }

    // The realm Sessions gives a start's row to draw, and what a start is
    // left to say by what its row showed, at each count of realms linked:
    // this machine's realm, or the one whose node is asked, as a start on
    // another machine names it.
    function realmsDrawn() {
        const word = ["PI_REALM_CHOSEN_BY=launcher"];
        const drawn = [0, 1, 2].map(linked => {
            Sessions.realmsLinked = linked;
            return [Sessions.realmDrawn(), Sessions.realmDrawn("cove")];
        });
        Expect.same("a start's row is given its realm to draw only where two or more are"
            + " linked: this machine's, or the one whose node is asked",
            drawn, [["", ""], ["", ""], ["harbour", "cove"]]);
        // A line typed to no session is a disclosure and no choice, so the realm it
        // speaks to is said however many are linked, one above all (Y2YBTS,
        // 2026-12-17 [4c2abebf]).
        Expect.same("the realm a line to no session speaks to is this machine's, said"
            + " whether none, one or two are linked",
            [0, 1, 2].map(linked => {
                Sessions.realmsLinked = linked;
                return Sessions.realmSpokenTo;
            }), ["harbour", "harbour", "harbour"]);
        Expect.same("with two linked a start is left the word only by a press that showed"
            + " the realm it goes into, first",
            [Sessions.chose({ noted: "cove \u00b7 ready" }, "cove"),
                Sessions.chose({ noted: "harbour" }), Sessions.chose({ noted: "harbour" }, "cove"),
                Sessions.chose({ noted: "cove" }), Sessions.chose({ noted: "ready \u00b7 cove" },
                    "cove"), Sessions.chose(null, "cove"), Sessions.chose(undefined),
                Sessions.chose({})],
            [word, word, [], [], [], [], [], []]);
        const asks = (among, tail) => ["mycelium", "--realm", among, "start", "--need",
            "machine=skiff", "--", "env", "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-KEEL"].concat(tail);
        Expect.same("a start on another machine asks its realm's node, its pi left the word"
            + " only where the row pressed showed that realm",
            [Sessions.startsElsewhere("skiff", "QEST-KEEL", "",
                { among: "cove", press: { noted: "cove \u00b7 ready" } }),
                Sessions.startsElsewhere("skiff", "QEST-KEEL", "",
                    { among: "cove", press: { noted: "harbour \u00b7 ready" } }),
                Sessions.startsElsewhere("skiff", "QEST-KEEL", "", { among: "cove" }),
                Sessions.startsElsewhere("skiff", "QEST-KEEL", "",
                    { press: { noted: "harbour \u00b7 ready" } }),
                Sessions.startsElsewhere("skiff", "QEST-KEEL", "")],
            [asks("cove", word.concat(["pi"])), asks("cove", ["pi"]), asks("cove", ["pi"]),
                asks("harbour", word.concat(["pi"])), asks("harbour", ["pi"])]);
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
            said: Report.said.length, shows: at.shows.length, node: root.nodeAsked.length,
            at: Date.now(), told: one.address === "" };
        if (one.press !== undefined) {
            one.press();
            return;
        }
        root.reopens(one.id);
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
                    then(command.includes("start") ? GoToCases.startTook(command) : "");
                };
                GoToCases.undecided(Sessions);
                GoToCases.desk(Sessions, Niri, terminals);
                at.windows = running;
                step = 0;
                begin(steps[0]);
                return;
            }
            const one = steps[step];
            // The node tells of the session running once it is due an
            // ostiole, as its pi would say so after it was begun: under
            // the step's id, or the one the shell minted, the only one
            // due; a step that presses several waits until each is due
            // (`dues`), and one whose session never runs tells of none
            // (`untold`).
            const waiting = Object.keys(Sessions.rowsDue);
            const due = one.id ?? waiting[0];
            if (!pressed.told && due !== undefined && Sessions.rowsDue[due] !== undefined
                && waiting.length >= (one.dues ?? 1)) {
                pressed = Object.assign({}, pressed, { told: true, began: due });
                (one.then ?? (() => {}))();
                if (one.untold !== true)
                    tells(due, one.address, undefined, one.started);
            }
            const saw = one.saw ?? came;
            const ended = one.ended ? pressed.told && one.ended()
                : JSON.stringify(saw()) === JSON.stringify(one.meant(pressed.began));
            // Every end here comes of a stand-in that answers at once, of
            // the patience a step set short, or of the shell trying the
            // address again, two seconds after it dropped.
            if (!ended && Date.now() - pressed.at < 10000)
                return;
            Expect.same(one.path, saw(), one.meant(pressed.began));
            (one.also ?? (() => {}))(pressed.began);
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
    // Lays a plain file at the address's name once the stand-in has let
    // it go: a connection to it is refused.
    FileView {
        id: left

        path: at.path
        preload: false
        blockWrites: true
        printErrors: false
    }
    // Reads the name back, apart from the view that laid it, which holds
    // the words it was given whether or not they reached the name.
    FileView {
        id: name

        path: at.path
        preload: false
        blockLoading: true
        printErrors: false
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }
}
