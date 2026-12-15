pragma ComponentBehavior: Bound
// Drives Go To to each of its ends (modules/quickshell/Sessions.qml's
// goTo; the seam's Go To, modules/agents/contract), with the machine's node
// and niri stood in, the ostioles' own files laid under the runtime folder
// as two that run would lay them, and a program standing in for `ostiole
// --to PID ADDRESS` (tests/stand-ins/ostiole-asked.sh), which ends as the
// cell's name says: 0 for one it shows, 69 where none answered, 77 where
// it refused, never for one named so, and 64 for any ask but one of the ostiole used last or of
// one whose file says it is on that cell. A cell with a window of its own
// on this desk is raised there; else the ostiole already on it, asked as
// any is since a file outlives an ostiole killed outright, or the one used
// last is turned to it and raised; else a new ostiole opens on the cell,
// wherever it runs, and is raised by the next press, never a second. With
// no Ostiole installed a cell this desk holds opens its own window and one
// that runs on another machine its bare join. An ostiole that never
// answers is waited for only so long. A cell with no window to open is
// refused as it's pressed, no ostiole asked. One parked here is woken by
// the press, and a new ostiole opens on it once the node takes the wake,
// with no window of its own as it runs though one was asked for; one
// whose own window is still open has that raised and no ostiole, and one
// whose window niri no longer lists its ostiole; a wake answered too
// late, or after the focus moved, opens its ostiole without the focus,
// said to the journal, or leaves one already on the cell unraised, while
// a layer giving the keys back to the window they were in moves nothing,
// nor one that has them still, and one taking them since the press
// does, as he types in it, on an empty workspace and after another too;
// one the node tells of running before it answers still opens no window
// of its own; one refused opens none and keeps the window asked
// for before; a press on a cell that wakes another going by its address
// shows the one pressed; one whose Ostiole went between the press and the
// answer opens its own window, never its address as a program; and one
// pressed with no wake of the press's gets its new ostiole at once, the
// one used last not asked. And the ostiole his Reopen Them All ends in
// (Sessions.qml's ostioleForAll) is the one used last, raised, though
// another is on no cell. It exits 0 once that holds, and otherwise 1,
// saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // The Ostiole's entry as the launcher would read it, its program the
    // stand-in's.
    readonly property var entry: [Quickshell.env("OSTIOLE_STANDS_IN"), "--hold"]

    // The desk's windows as the windows daemon tells of them: two terminals
    // of his with an ostiole in each, 51's used after 50's, a third used
    // after both that no ostiole says it runs in, and a fourth used before
    // them all, which the file of an ostiole killed outright still names.
    function desk(id, pid, order) {
        return { key: `window:${id}`, id, pid, opened: "kitty", workspace: 40, column: id,
            down: 1, order };
    }
    readonly property var terminals: [desk(50, 500, 5), desk(51, 600, 9), desk(52, 700, 20),
        desk(53, 650, 3)]
    function keep(windows) {
        const kept = Object.create(null);
        for (const window of windows)
            kept[window.key] = window;
        Sessions.windowsKept = kept;
        const listed = Object.assign({}, Niri.windows);
        for (const window of windows)
            listed[window.id] = { id: window.id, pid: window.pid, workspace_id: 40,
                opened: window.opened, layout: { pos_in_scrolling_layout: [window.id, 1] } };
        Niri.windows = listed;
        Niri.revision += 1;
    }

    function find(address) {
        return Sessions.running.find(session => session.address === address);
    }
    // Whether a press ended in a new ostiole on `address`, in a window of
    // the sessions' terminal named for it, and raised none.
    function opened(address, raised, spawned, named) {
        return spawned.length === 1 && named.length === 1 && raised.length === 0
            && spawned[0].endsWith(` ${root.entry.join(" ")} -- ${address}`)
            && Sessions.aPortalsName(named[0]);
    }
    // A parked cell's record told again under another title: the node's
    // stand-in tells it once it has answered that cell's wake, so a step
    // that waits for the title has seen the shell hear the answer.
    function again(id, address, fields, also) {
        return { changed: [Object.assign(GoToCases.napping(Sessions.machine, id, address),
            fields ?? {}, { told: "0000000000000002", presence: { session: id,
                addresses: [address].concat(also ?? []), state: "parked",
                title: "again" } })] };
    }
    // Whether the one window a press opened was left without the focus:
    // told no activation, and not the window Go To waits to focus.
    function behind(spawned, named) {
        return spawned[0].startsWith("env -u XDG_ACTIVATION_TOKEN ")
            && Sessions.goingTo?.app !== named[0];
    }
    // Whether each wake the node was asked for is of these cells, in order.
    function woke(addresses) {
        return node.steers.join() === addresses.map(one => `${one} wake`).join();
    }
    // What the journal was told of a window on the cell at `address`.
    function journal(address) {
        return Report.said.filter(line => line.includes(` on ${address}`)
            && !line.startsWith("steered ")).join("|");
    }
    // Where a parked cell's window was as it went to sleep, asked for.
    function slept(id) {
        Sessions.keepPlaces({ [id]: { workspace: 41, column: 1, at: Date.now(),
            slept: true, asleep: true, asked: true } });
    }
    // A window of a parked cell's own that the windows daemon still
    // names and niri no longer lists.
    readonly property var stale: ({ key: "window:71", id: 71, pid: 900,
        opened: "pi-session.78", workspace: 41, column: 2, down: 1, order: 1 })
    // A window of a parked cell's own that the desk still lists.
    readonly property var own: ({ key: "window:70", id: 70, pid: 900, opened: "pi-session.77",
        workspace: 41, column: 1, down: 1, order: 2 })
    // How long a Go To's window is waited for, as the shell began with.
    property int patience: 0
    // A window niri lists, opened under `named`.
    function lists(id, named) {
        const window = { id, pid: 800, workspace_id: 41, opened: named,
            layout: { pos_in_scrolling_layout: [id, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { [String(id)]: window });
        Niri.revision += 1;
        Niri.windowOpenedOrChanged(window);
    }
    // The sessions the node holds, none with a window here, each named for
    // how the Ostiole's stand-in ends when asked to turn a window to it.
    readonly property var sessions: {
        const here = Sessions.machine;
        return [GoToCases.held(here, "s-turned", "TURNSHOWN"),
            GoToCases.away(here, "s-lately", "LATELYSHOWN"),
            GoToCases.held(here, "s-stale", "STALENONE"),
            GoToCases.held(here, "s-held", "HELDNONE"),
            GoToCases.held(here, "s-moved-none", "MOVEDNONE"),
            GoToCases.hosted(here, "s-moved-refused", "MOVEDREFUSED"),
            GoToCases.hosted(here, "s-seen-refused", "SEENREFUSED"),
            GoToCases.hosted(here, "s-hosted", "HOSTREFUSED"),
            GoToCases.away(here, "s-away", "AWAYNONE"),
            GoToCases.held(here, "s-hung", "HUNGNEVER"),
            GoToCases.held(here, "s-untied", "UNTIEDSHOWN"),
            GoToCases.away(here, "s-bare", "BARESHOWN"),
            GoToCases.held(here, "s-own", "OWNHELD"),
            GoToCases.napping(here, "s-napped", "NAPSHOWN"),
            GoToCases.napping(here, "s-denied", "NAPDENIED"),
            Object.assign(GoToCases.napping(here, "s-windowed", "NAPWINDOW"),
                { window: { app_id: "pi-session.77" } }),
            GoToCases.napping(here, "s-slow", "NAPSLOW"),
            GoToCases.napping(here, "s-moved", "NAPMOVED"),
            GoToCases.napping(here, "s-gone", "NAPGONE"),
            Object.assign(GoToCases.napping(here, "s-stale-own", "NAPSTALE"),
                { window: { app_id: "pi-session.78" } }),
            GoToCases.held(here, "s-other", "OTHERHELD"),
            Object.assign(GoToCases.napping(here, "s-nap-other", "NAPOTHER"),
                { presence: { session: "s-nap-other", addresses: ["NAPOTHER", "OTHERHELD"],
                    state: "parked" } }),
            GoToCases.napping(here, "s-layer", "NAPLAYER"),
            GoToCases.napping(here, "s-typing", "NAPTYPING"),
            GoToCases.napping(here, "s-both", "NAPBOTH"),
            GoToCases.napping(here, "s-empty", "NAPEMPTY"),
            GoToCases.napping(here, "s-next", "NAPNEXT"),
            GoToCases.napping(here, "s-listed", "NAPLISTED"),
            GoToCases.napping(here, "s-early", "NAPEARLY"),
            GoToCases.napping(here, "s-nap-own", "NAPOWN"),
            GoToCases.napping(here, "s-plain", "NAPPLAIN"),
            Object.assign(GoToCases.away(here, "s-wordless", "WORDLESS"), { attach: [] }),
            Object.assign(GoToCases.held(here, "s-unheld", "UNHELD"), { held: null }),
            Object.assign(GoToCases.hosted(here, "s-unviewed", "UNVIEWED"), { attach: [] })];
    }

    // What Sessions said it couldn't open, each as its signal and the
    // cell's address.
    property var told: []
    // Each program an ostiole's ask ran, by its words.
    property var asked: []
    function listen() {
        const ask = Sessions.asksOstiole;
        Sessions.asksOstiole = (command, then) => {
            root.asked.push(command);
            return ask(command, then);
        };
    }

    function raises(since) {
        return Niri.acts.slice(since).filter(act => act.FocusWindow)
            .map(act => act.FocusWindow.id);
    }
    function opens(since) {
        return Niri.acts.slice(since).filter(act => act.OpenNextWindowOn)
            .map(act => act.OpenNextWindowOn.app_id);
    }

    // Each Go To in turn: `sets` lays what it stands on, and `ends` says
    // whether its end has come, given what niri was asked since the press.
    readonly property var steps: [
        { address: "TURNSHOWN", path: "a cell held here, with the ostiole used last showing it",
            twice: true,
            ends: (raised, spawned) => raised.join() === "51" && spawned.length === 0 },
        { address: "LATELYSHOWN",
            path: "a cell an ostiole is on already, though not the one used last",
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0
                && root.asked.some(one => one.slice(1).join(" ") === "--to 9001 LATELYSHOWN") },
        { address: "LATELYSHOWN",
            path: "that cell again, the focus moved before its ostiole answered",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && root.journal("LATELYSHOWN").endsWith("|left the ostiole already on LATELYSHOWN "
                + "where it is, window 50: the focus moved since the press") },
        { address: "LATELYSHOWN",
            path: "that cell once more, pressed again from the window he went to",
            twice: true,
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0 },
        { address: "NAPSHOWN", path: "a cell parked here, woken by the press", wakes: true,
            sets: () => {
                root.slept("s-napped");
                node.after = { NAPSHOWN: { changed: [Object.assign(GoToCases.held(
                    Sessions.machine, "s-napped", "NAPSHOWN"), { told: "0000000000000001" })] } };
            },
            ends: (raised, spawned, named) => root.find("NAPSHOWN") !== undefined
                && root.opened("NAPSHOWN", raised, spawned, named)
                && !root.behind(spawned, named) && root.woke(["NAPSHOWN"])
                && root.asked.length === root.pressed.asked },
        { address: "NAPWINDOW", path: "a cell parked here whose own window is still open",
            wakes: true,
            sets: () => {
                root.keep(root.terminals.concat([root.own]));
                node.after = { NAPWINDOW: root.again("s-windowed", "NAPWINDOW",
                    { window: { app_id: "pi-session.77" } }) };
            },
            ends: (raised, spawned) => raised.join() === "70" && spawned.length === 0
                && Sessions.parkedAs("NAPWINDOW")?.presence?.title === "again"
                && root.woke(["NAPSHOWN", "NAPWINDOW"]) },
        { address: "NAPSTALE", path: "a cell parked here whose own window niri no longer lists",
            wakes: true,
            sets: () => {
                root.keep(root.terminals);
                Sessions.windowsKept = Object.assign({}, Sessions.windowsKept,
                    { [root.stale.key]: root.stale });
                node.after = { NAPSTALE: root.again("s-stale-own", "NAPSTALE",
                    { window: { app_id: "pi-session.78" } }) };
            },
            ends: (raised, spawned, named) => root.opened("NAPSTALE", raised, spawned, named)
                && Sessions.parkedAs("NAPSTALE")?.presence?.title === "again"
                && root.woke(["NAPSHOWN", "NAPWINDOW", "NAPSTALE"]) },
        { address: "NAPSLOW", path: "a cell parked here whose wake is answered too late",
            wakes: true,
            sets: () => {
                root.keep(root.terminals);
                Sessions.goToPatience = 0;
                node.after = { NAPSLOW: root.again("s-slow", "NAPSLOW") };
            },
            clears: () => {
                Sessions.goToPatience = root.patience;
            },
            ends: (raised, spawned, named) => root.opened("NAPSLOW", raised, spawned, named)
                && root.behind(spawned, named)
                && Sessions.parkedAs("NAPSLOW")?.presence?.title === "again"
                && new RegExp("^opened an ostiole on NAPSLOW, held here, left where it opened: "
                    + "its wake answered \\d+ s after the press$").test(root.journal("NAPSLOW"))
                && root.woke(["NAPSHOWN", "NAPWINDOW", "NAPSTALE", "NAPSLOW"]) },
        { address: "NAPMOVED",
            path: "a cell parked here, the focus moved before its wake was answered",
            wakes: true,
            sets: () => {
                node.after = { NAPMOVED: root.again("s-moved", "NAPMOVED") };
            },
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("NAPMOVED", raised, spawned, named)
                && root.behind(spawned, named)
                && Sessions.parkedAs("NAPMOVED")?.presence?.title === "again"
                && root.journal("NAPMOVED") === "opened an ostiole on NAPMOVED, held here, "
                + "left where it opened: the focus moved since the press" },
        { address: "NAPDENIED", path: "a cell parked here whose wake the node refuses",
            wakes: true,
            sets: () => root.slept("s-denied"),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && root.woke(["NAPSHOWN", "NAPWINDOW", "NAPSTALE", "NAPSLOW", "NAPMOVED",
                    "NAPDENIED"])
                && root.told.slice(root.pressed.told).join() === "unsteered NAPDENIED wake"
                && Sessions.keptPlaces["s-denied"]?.asked === true
                && root.asked.length === root.pressed.asked },
        { address: "OTHERHELD",
            path: "a cell held here, pressed where one parked goes by its address too",
            wakes: true,
            sets: () => {
                node.after = { NAPOTHER: root.again("s-nap-other", "NAPOTHER", {},
                    ["OTHERHELD"]) };
            },
            ends: (raised, spawned, named) => root.opened("OTHERHELD", raised, spawned, named)
                && Sessions.parkedAs("NAPOTHER")?.presence?.title === "again"
                && node.steers.length === 7 && node.steers[6] === "NAPOTHER wake" },
        { address: "NAPPLAIN", path: "a cell parked here, pressed with no wake of the press's",
            atOnce: true,
            ends: (raised, spawned, named) => root.opened("NAPPLAIN", raised, spawned, named)
                && node.steers.length === 7 && root.asked.length === root.pressed.asked },
        { address: "STALENONE", path: "a cell the file of an ostiole killed outright still names",
            ends: (raised, spawned, named) => root.opened("STALENONE", raised, spawned, named) },
        { address: "WORDLESS", path: "a cell on another machine with no words to join it by",
            refused: "unjoined WORDLESS" },
        { address: "UNHELD", path: "a cell here that nothing holds", refused: "unopened UNHELD" },
        { address: "UNVIEWED", path: "a cell pi's host runs with no words to view it by",
            refused: "unhosted UNVIEWED hosted" },
        { address: "HELDNONE", path: "a cell held here that no ostiole answered for",
            ends: (raised, spawned, named) => root.opened("HELDNONE", raised, spawned, named) },
        { address: "MOVEDNONE",
            path: "a cell held here that no ostiole answered for, the focus moved before that",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("MOVEDNONE", raised, spawned, named)
                && root.behind(spawned, named)
                && root.journal("MOVEDNONE") === "opened an ostiole on MOVEDNONE, held here, "
                + "left where it opened: the focus moved since the press" },
        { address: "MOVEDREFUSED",
            path: "a cell pi's host runs here that the ostiole refused, the focus moved "
                + "before that",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("MOVEDREFUSED", raised, spawned, named)
                && root.behind(spawned, named)
                && root.journal("MOVEDREFUSED") === "opened an ostiole on MOVEDREFUSED, held "
                + "here, left where it opened: the focus moved since the press" },
        { address: "SEENREFUSED",
            path: "a cell pi's host runs here that the ostiole refused, its own viewer "
                + "listed and the focus moved before that",
            then: () => {
                GoToCases.keys(Niri, 52, 52);
                root.lists(62, Sessions.viewerOf(root.find("SEENREFUSED").presence));
            },
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Report.said.includes("left the viewer of SEENREFUSED where it is, "
                + "window 62: the focus moved since the press") },
        { address: "HOSTREFUSED", path: "a cell pi's host runs here that the ostiole refused",
            ends: (raised, spawned, named) =>
                root.opened("HOSTREFUSED", raised, spawned, named) },
        { address: "HOSTREFUSED", path: "that cell again, the ostiole opened on it listed by then",
            sets: () => root.lists(61, Sessions.portalNamed("HOSTREFUSED")),
            ends: (raised, spawned) => raised.join() === "61" && spawned.length === 0 },
        { address: "HOSTREFUSED", path: "that cell once more, a viewer of its own open by then",
            sets: () => root.lists(60, Sessions.viewerOf(root.find("HOSTREFUSED").presence)),
            atOnce: true,
            ends: (raised, spawned) => raised.join() === "60" && spawned.length === 0 },
        { address: "AWAYNONE", path: "a cell on another machine that no ostiole answered for",
            ends: (raised, spawned, named) => root.opened("AWAYNONE", raised, spawned, named) },
        // No step after this one asks an ostiole, so the short patience it sets cuts
        // no other ask short. It is also what lets the check see a wait that outlives
        // its ask: every wait still standing takes the short patience as it is set and
        // fires inside the run, where the throw guard reads what it does.
        { address: "HUNGNEVER", path: "a cell held here whose ostiole never answers",
            sets: () => {
                Sessions.ostiolePatience = 1000;
            },
            twice: true,
            ends: (raised, spawned, named) => root.opened("HUNGNEVER", raised, spawned, named)
                && Sessions.ostioleTurning === "" },
        { address: "UNTIEDSHOWN", path: "a cell held here with no ostiole in any window listed",
            sets: () => root.keep([root.terminals[2]]),
            ends: (raised, spawned, named) =>
                root.opened("UNTIEDSHOWN", raised, spawned, named) },
        { address: "BARESHOWN", path: "a cell on another machine with no Ostiole installed",
            sets: () => {
                root.keep(root.terminals);
                Sessions.portalWords = [];
            },
            atOnce: true,
            ends: (raised, spawned) => spawned.length === 1 && raised.length === 0
                && spawned[0].endsWith(" ssh -t -- elsewhere mycelium attach s-bare") },
        { address: "OWNHELD", path: "a cell held here with no Ostiole installed",
            atOnce: true,
            ends: (raised, spawned, named) => spawned.length === 1 && named.length === 1
                && spawned[0].includes(`/pi-sessions/kitty.sock ${named[0]} `)
                && spawned[0].endsWith(" harbour s-own") && !Sessions.aPortalsName(named[0])
                && raised.length === 0 },
        { address: "NAPOWN", path: "a cell parked here, woken with no Ostiole installed",
            wakes: true,
            sets: () => {
                node.after = { NAPOWN: root.again("s-nap-own", "NAPOWN") };
            },
            ends: (raised, spawned, named) => spawned.length === 1 && named.length === 1
                && spawned[0].endsWith(" harbour s-nap-own") && !Sessions.aPortalsName(named[0])
                && raised.length === 0
                && Sessions.parkedAs("NAPOWN")?.presence?.title === "again"
                && node.steers.length === 8 && node.steers[7] === "NAPOWN wake" },
        { address: "NAPGONE",
            path: "a cell parked here whose Ostiole went before its wake was answered",
            wakes: true,
            sets: () => {
                Sessions.portalWords = root.entry;
                node.after = { NAPGONE: root.again("s-gone", "NAPGONE") };
            },
            then: () => {
                Sessions.portalWords = [];
            },
            ends: (raised, spawned, named) => spawned.length === 1 && named.length === 1
                && spawned[0].endsWith(" harbour s-gone") && !Sessions.aPortalsName(named[0])
                && raised.length === 0
                && Sessions.parkedAs("NAPGONE")?.presence?.title === "again"
                && node.steers.length === 9 && node.steers[8] === "NAPGONE wake",
            clears: () => {
                Sessions.portalWords = root.entry;
            } },
        { address: "NAPLAYER",
            path: "a cell parked here, pressed while a layer had the keys it then gave back",
            wakes: true,
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                node.after = { NAPLAYER: root.again("s-layer", "NAPLAYER") };
            },
            then: () => GoToCases.keys(Niri, 90, 90),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("NAPLAYER", raised, spawned, named)
                && !root.behind(spawned, named)
                && Sessions.parkedAs("NAPLAYER")?.presence?.title === "again"
                && node.steers.length === 10 && node.steers[9] === "NAPLAYER wake" },
        { address: "NAPLISTED",
            path: "a cell parked here with an ostiole on it, the focus moved before the answer",
            wakes: true,
            sets: () => {
                root.lists(62, Sessions.portalNamed("NAPLISTED"));
                node.after = { NAPLISTED: root.again("s-listed", "NAPLISTED") };
            },
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Sessions.parkedAs("NAPLISTED")?.presence?.title === "again"
                && root.journal("NAPLISTED") === "left the ostiole opened on NAPLISTED where "
                + "it is, window 62: the focus moved since the press"
                && node.steers.length === 11 && node.steers[10] === "NAPLISTED wake" },
        { address: "NAPEARLY",
            path: "a cell parked here that the node tells of running before it answers the wake",
            wakes: true,
            sets: () => {
                root.slept("s-early");
                const runs = fields => ({ changed: [Object.assign(GoToCases.held(
                    Sessions.machine, "s-early", "NAPEARLY"), fields)] });
                node.before = { NAPEARLY: runs({ told: "0000000000000001" }) };
                node.after = { NAPEARLY: runs({ told: "0000000000000002", presence: {
                    session: "s-early", addresses: ["NAPEARLY"], title: "again" } }) };
            },
            ends: (raised, spawned, named) => root.opened("NAPEARLY", raised, spawned, named)
                && !root.behind(spawned, named)
                && root.find("NAPEARLY")?.presence?.title === "again"
                && node.steers.length === 12 && node.steers[11] === "NAPEARLY wake" },
        { address: "NAPTYPING",
            path: "a cell parked here, a layer taking the keys before its wake was answered",
            wakes: true,
            sets: () => {
                GoToCases.keys(Niri, 90, 90);
                node.after = { NAPTYPING: root.again("s-typing", "NAPTYPING") };
            },
            then: () => GoToCases.keys(Niri, null, 90),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("NAPTYPING", raised, spawned, named)
                && root.behind(spawned, named)
                && Sessions.parkedAs("NAPTYPING")?.presence?.title === "again"
                && root.journal("NAPTYPING") === "opened an ostiole on NAPTYPING, held here, "
                + "left where it opened: the focus moved since the press"
                && node.steers.length === 13 && node.steers[12] === "NAPTYPING wake" },
        { address: "NAPBOTH",
            path: "a cell parked here, pressed from a layer that has the keys still at the answer",
            wakes: true,
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                node.after = { NAPBOTH: root.again("s-both", "NAPBOTH") };
            },
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("NAPBOTH", raised, spawned, named)
                && !root.behind(spawned, named)
                && Sessions.parkedAs("NAPBOTH")?.presence?.title === "again"
                && node.steers.length === 14 && node.steers[13] === "NAPBOTH wake" },
        { address: "NAPEMPTY",
            path: "a cell parked here, pressed on an empty workspace, a layer of the shell's "
                + "taking the keys before the answer",
            wakes: true,
            sets: () => {
                GoToCases.keys(Niri, null, null);
                node.after = { NAPEMPTY: root.again("s-empty", "NAPEMPTY") };
            },
            then: () => Sessions.layerTook("the launcher"),
            clears: () => Sessions.layerLeft("the launcher"),
            ends: (raised, spawned, named) => root.opened("NAPEMPTY", raised, spawned, named)
                && root.behind(spawned, named)
                && Sessions.parkedAs("NAPEMPTY")?.presence?.title === "again"
                && root.journal("NAPEMPTY") === "opened an ostiole on NAPEMPTY, held here, "
                + "left where it opened: the focus moved since the press"
                && node.steers.length === 15 && node.steers[14] === "NAPEMPTY wake" },
        { address: "NAPNEXT",
            path: "a cell parked here, pressed from a layer, another of the shell's taking "
                + "the keys before the answer",
            wakes: true,
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                Sessions.layerTook("the talk line");
                node.after = { NAPNEXT: root.again("s-next", "NAPNEXT") };
            },
            then: () => {
                Sessions.layerLeft("the talk line");
                Sessions.layerTook("the launcher");
            },
            clears: () => {
                Sessions.layerLeft("the launcher");
                GoToCases.keys(Niri, null, null);
            },
            ends: (raised, spawned, named) => root.opened("NAPNEXT", raised, spawned, named)
                && root.behind(spawned, named)
                && Sessions.parkedAs("NAPNEXT")?.presence?.title === "again"
                && root.journal("NAPNEXT") === "opened an ostiole on NAPNEXT, held here, "
                + "left where it opened: the focus moved since the press"
                && node.steers.length === 16 && node.steers[15] === "NAPNEXT wake" },
        { address: "", reopens: true,
            path: "his Reopen Them All's ostiole, one open on no cell and another used after it",
            sets: () => {
                Sessions.portalWords = root.entry;
                // 50's, on a cell, is now used after 51's, which is on none.
                root.keep(root.terminals.map(one => one.id === 50 ? root.desk(50, 500, 30)
                    : one));
            },
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0 }
    ]
    property int step: -1
    // How much niri had been asked as the step's Go To was pressed, and
    // when that was.
    property var pressed: null

    // Which ostiole is chosen, by the files and windows alone.
    function chosen() {
        const running = Ostioles.open("9001 500 LATELY\n9002 600 -\n9003 a line of no ostiole\n"
            + "9004 - AFLOAT\n9005 900 REEF\n9006 900 SHOAL\n9007 950 ATOLL\n\n");
        Expect.expect("only a line an ostiole in a terminal writes is one's",
            running.map(one => `${one.pid}:${one.kitty}:${one.cell}`).join()
            === "9001:500:LATELY,9002:600:,9005:900:REEF,9006:900:SHOAL,9007:950:ATOLL",
            JSON.stringify(running));
        const window = (id, pid, opened, on, order) =>
            ({ id, pid: String(pid), opened, on, order });
        const plain = [window(50, 500, "kitty", "", 5), window(51, 600, "kitty", "", 9),
            window(52, 700, "kitty", "", 20)];
        const said = one => one === null ? "none" : `${one.pid} ${one.window} ${one.shows}`;
        Expect.expect("the ostiole used last is chosen, never a later window with none in it",
            said(Ostioles.chosen(running, plain, "QUAY")) === "9002 51 false",
            said(Ostioles.chosen(running, plain, "QUAY")));
        Expect.expect("one already on the cell is chosen ahead of it",
            said(Ostioles.chosen(running, plain, "LATELY")) === "9001 50 true",
            said(Ostioles.chosen(running, plain, "LATELY")));
        // The sessions' kitty, 900, draws two the launcher opened, on REEF
        // and on SHOAL, and a session's own window; 950 draws one opened on
        // MOLE, turned to ATOLL since; 500 draws a second window.
        const mixed = [window(70, 900, "pi-session.0a", "REEF", 30),
            window(71, 900, "pi-session.0b", "SHOAL", 40), window(72, 900, "pi-session.7", "", 50),
            window(73, 950, "pi-session.0c", "MOLE", 45), window(50, 500, "kitty", "", 60),
            window(53, 500, "kitty", "", 61)];
        Expect.expect("of one terminal's, each is told by the cell it opened on and still shows",
            said(Ostioles.chosen(running, mixed.slice(0, 3), "QUAY")) === "9006 71 false"
            && said(Ostioles.chosen(running, mixed.slice(0, 3), "REEF")) === "9005 70 true",
            said(Ostioles.chosen(running, mixed.slice(0, 3), "QUAY")));
        Expect.expect("a terminal's one launcher-opened window is its ostiole's wherever it turned",
            said(Ostioles.chosen(running, mixed.slice(0, 4), "QUAY")) === "9007 73 false"
            && said(Ostioles.chosen(running, mixed.slice(0, 4), "ATOLL")) === "9007 73 true",
            said(Ostioles.chosen(running, mixed.slice(0, 4), "QUAY")));
        Expect.expect("a terminal of his that draws two windows names neither",
            said(Ostioles.chosen(running, mixed.slice(4), "QUAY")) === "none",
            said(Ostioles.chosen(running, mixed.slice(4), "QUAY")));
        Expect.expect("and with no ostiole running none is chosen",
            said(Ostioles.chosen([], plain, "QUAY")) === "none",
            said(Ostioles.chosen([], plain, "QUAY")));
    }

    function press(one) {
        (one.sets ?? (() => {}))();
        pressed = { acts: Niri.acts.length, spawns: Niri.spawns.length, at: Date.now(),
            asked: asked.length, told: told.length };
        if (one.unpressed === true)
            return;
        if (one.reopens === true) {
            // The ostiole his Reopen Them All ends in, asked as its press asks.
            Sessions.ostioleForAll();
            return;
        }
        const napped = one.wakes === true ? Sessions.parkedAs(one.address) : null;
        const went = napped ? Sessions.wakeToGo(napped, find(one.address) ?? napped)
            : Sessions.goTo(find(one.address) ?? Sessions.parkedAs(one.address));
        if (one.refused !== undefined) {
            // Refused inside the press, while what pressed still listens:
            // an ostiole asked first answered that it went, and the
            // refusal came after, to nobody.
            Expect.expect(`Go To on ${one.path} is refused as it's pressed, no ostiole asked`,
                went === false && told.slice(pressed.told).join() === one.refused
                && asked.length === pressed.asked && Sessions.ostioleTurning === "",
                JSON.stringify([went, told.slice(pressed.told), asked.slice(pressed.asked)]));
            return;
        }
        Expect.expect(`Go To on ${one.path} went`, went === true, String(went));
        // What a step changes once its press has answered, before the
        // node's answer to its wake is heard.
        (one.then ?? (() => {}))();
        if (one.twice === true) {
            // A second press while the ostiole is asked went too, and asks
            // nothing again.
            const again = Sessions.goTo(find(one.address));
            Expect.expect(`a second Go To on ${one.path} went, asking nothing again`,
                again === true && asked.length === pressed.asked + 1,
                JSON.stringify([again, asked.slice(pressed.asked)]));
        }
        if (one.atOnce === true)
            Expect.expect(`${one.path} is answered at once, no ostiole asked`, ended(one),
                said());
    }
    function ended(one) {
        if (one.refused !== undefined)
            return raises(pressed.acts).length + Niri.spawns.length - pressed.spawns === 0;
        return one.ends(raises(pressed.acts), Niri.spawns.slice(pressed.spawns),
            opens(pressed.acts)) === true;
    }
    function said() {
        return JSON.stringify([Niri.acts.slice(pressed.acts), Niri.spawns.slice(pressed.spawns),
            node.steers, Report.said]);
    }

    function check() {
        try {
            if (step < 0) {
                if (!sessions.every(one => find(one.presence.addresses[0])
                    || Sessions.parkedAs(one.presence.addresses[0])))
                    return;
                chosen();
                listen();
                Sessions.portalWords = entry;
                patience = Sessions.goToPatience;
                keep(terminals);
                step = 0;
                press(steps[step]);
                return;
            }
            const one = steps[step];
            if (!ended(one)) {
                // Every end here comes of a stand-in that answers at once, or of a
                // patience the step set short.
                Expect.expect(`${one.path} ended as Go To ends it`, Date.now() - pressed.at < 10000,
                    said());
                return;
            }
            (one.clears ?? (() => {}))();
            step += 1;
            if (step === steps.length) {
                console.log("go to ends in the ostiole used last");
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

        function onUnjoined(session) {
            root.told.push(`unjoined ${session.address}`);
        }
        function onUnopened(session) {
            root.told.push(`unopened ${session.address}`);
        }
        function onUnsteered(session, why, act) {
            root.told.push(`unsteered ${session.address} ${act}`);
        }
        function onUnhosted(session, why) {
            root.told.push(`unhosted ${session.address} ${why}`);
        }
    }

    // The machine's node, stood in, holding the cells Go To is pressed on.
    GoToNode {
        id: node

        sessions: root.sessions
    }

    // A Go To that never ends is said by the path it was pressed on.
    Timer {
        running: true
        interval: 50000
        onTriggered: {
            const at = root.steps[root.step]?.path ?? "the node's sessions";
            Expect.fail(`${at} never came: ${JSON.stringify([Niri.acts, Niri.spawns])}`);
        }
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }
}
