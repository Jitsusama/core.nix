pragma ComponentBehavior: Bound
// Drives Go To to each of its ends (modules/quickshell/Sessions.qml's
// goTo; the seam's Go To, modules/agents/contract), with the machine's node
// and niri stood in, and the one address every ostiole answers at stood in
// too (tests/stand-ins/ostioles-at.qml), listing two that run and
// answering a show as the cell's name says: shown for one named so, the
// code `no-answer` for one named NONE, `refused` for one named so, and
// nothing at all for one named NEVER. A cell with a window of its own
// on this desk is raised there; else the ostiole already on it, or the one
// used last, is asked to show it by the road a row's Reopen takes
// (Sessions.rowShown) and raised; else a new ostiole opens on the cell,
// wherever it runs, and is raised by the next press, never a second. With
// no Ostiole installed a cell this desk holds opens its own window and one
// that runs on another machine its bare join. An address that never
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
// one used last not asked. It exits 0 once that holds, and otherwise 1,
// saying what didn't. Long because its cases are steps of one run over
// the one stood-in node, desk and address, each standing on what the
// step before left.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases
import "Ostioles.js" as Ostioles

ShellRoot {
    id: root

    // The Ostiole's entry as the launcher would read it. Nothing runs it:
    // niri's stand-in keeps what it is asked to spawn.
    readonly property var entry: ["/run/ostiole", "--hold"]

    // The desk's windows as the windows daemon tells of them: two terminals
    // of his with an ostiole in each, 51's used after 50's, and a third
    // used after both that no ostiole says it runs in.
    function desk(id, pid, order) {
        return { key: `window:${id}`, id, pid, opened: "kitty", workspace: 40, column: id,
            down: 1, order };
    }
    readonly property var terminals: [desk(50, 500, 5), desk(51, 600, 9), desk(52, 700, 20)]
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
    // how the one address's stand-in answers a show of it.
    readonly property var sessions: {
        const here = Sessions.machine;
        return [GoToCases.held(here, "s-turned", "TURNSHOWN"),
            GoToCases.away(here, "s-lately", "LATELYSHOWN"),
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
    // How the one address answers a show of the cell at `address`, by its
    // name, where one is asked.
    function answersFor(address) {
        ostioles.showing = address.endsWith("NONE") ? "no-answer"
            : address.endsWith("REFUSED") ? "refused" : "shown";
    }
    // Whether the one address was asked nothing since the press.
    function unasked() {
        return ostioles.lists === root.pressed.lists
            && ostioles.shows.length === root.pressed.shows;
    }
    // How long an ask of the one address is waited for, as the shell began with.
    property int asksFor: 0
    // Lays his keys: in use, a key of his come now and the press standing
    // laid as made five seconds ago, so no clock is waited on for the key
    // to read as since it; or heard of and long still, as such a step
    // ends, since nothing ever heard of them reads as keys in use.
    function keysLaid(inUse) {
        if (inUse)
            Sessions.ostiolePress.at = Date.now() - 5000;
        Sessions.keysInUse = inUse;
        if (!inUse)
            Sessions.keysTouch = { inUse: false, came: 1, went: 2 };
    }
    // An ask the address kept back, held here while the rest are answered,
    // and how the shell shows a cell, kept while a step stands in for it.
    property var heldBack: []
    property var shows: null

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
            ends: (raised, spawned) => raised.join() === "51" && spawned.length === 0
                && ostioles.shows.slice(root.pressed.shows).join() === "TURNSHOWN window:9002" },
        { address: "LATELYSHOWN",
            path: "a cell an ostiole is on already, though not the one used last",
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0
                && ostioles.shows.slice(root.pressed.shows).join()
                    === "LATELYSHOWN window:9001" },
        { address: "LATELYSHOWN",
            path: "that cell again, the focus moved before its ostioles were listed",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Report.said.includes("found LATELYSHOWN in the ostiole in window 50 and left "
                    + "it where it is, for his Go To: the focus moved since the press")
                && root.told.slice(root.pressed.told).join() === "unhosted LATELYSHOWN heldBehind"
                && ostioles.shows.length === root.pressed.shows },
        { address: "LATELYSHOWN",
            path: "that cell once more, pressed again from the window he went to",
            twice: true,
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0 },
        // His keys stayed where they were, so the focus tells nothing of
        // them: the press's own time does, and a second press renews it.
        { address: "LATELYSHOWN", path: "that cell, a key of his come since in the same window",
            then: () => root.keysLaid(true),
            clears: () => root.keysLaid(false),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Report.said.includes("found LATELYSHOWN in the ostiole in window 50 and left "
                    + "it where it is, for his Go To: his keys or pointer were used since the "
                    + "press") },
        { address: "LATELYSHOWN", path: "that cell, pressed again after that key",
            twice: true,
            then: () => root.keysLaid(true),
            clears: () => root.keysLaid(false),
            ends: (raised, spawned) => raised.join() === "50" && spawned.length === 0 },
        // A road that threw would never let its cell go: one asked for
        // longer than its two asks can wait is asked afresh.
        { address: "TURNSHOWN", path: "the first cell, its road never ended, pressed long after",
            sets: () => {
                root.shows = Sessions.ostioleShows;
                Sessions.ostioleShows = () => {};
            },
            then: () => {
                Sessions.ostioleShows = root.shows;
                Sessions.ostiolePress.began -= 2 * Sessions.ostiolePatience + Sessions.goToPatience;
                Sessions.goTo(root.find("TURNSHOWN"));
            },
            ends: (raised, spawned) => raised.join() === "51" && spawned.length === 0
                && ostioles.shows.slice(root.pressed.shows).join() === "TURNSHOWN window:9002" },
        // Two cells asked at once, the first's ostioles slow to be listed:
        // its end, come after the second's press, lets the second go on.
        { address: "TURNSHOWN", path: "the first cell's ostioles slow, another pressed meanwhile",
            sets: () => {
                ostioles.keeps = true;
            },
            then: () => Sessions.goTo(root.find("LATELYSHOWN")),
            ends: () => ostioles.kept.length === 2 && Sessions.ostioleTurning === "LATELYSHOWN" },
        { address: "TURNSHOWN", path: "the first cell's ostioles listed, the other's still slow",
            unpressed: true,
            sets: () => {
                root.heldBack = ostioles.kept.slice(1);
                ostioles.kept = ostioles.kept.slice(0, 1);
                ostioles.keeps = false;
                ostioles.answers();
            },
            ends: raised => raised.join() === "51" && Sessions.ostioleTurning === "LATELYSHOWN"
                && Sessions.ostiolePress !== null },
        { address: "LATELYSHOWN", path: "the other cell's ostioles listed at last", unpressed: true,
            sets: () => {
                ostioles.kept = root.heldBack;
                ostioles.answers();
            },
            ends: raised => raised.join() === "50" && Sessions.ostioleTurning === "" },
        // Read once as the list came, a focus that moved while the show
        // was out was raised over.
        { address: "TURNSHOWN", path: "the first cell, its ostioles slow to be listed",
            sets: () => {
                ostioles.keeps = true;
            },
            ends: () => ostioles.kept.length === 1 },
        { address: "TURNSHOWN", path: "its ostioles listed, the one asked to show it slow too",
            unpressed: true,
            sets: () => ostioles.answers(),
            ends: () => ostioles.kept.some(one => one.show !== undefined) },
        { address: "TURNSHOWN", path: "its show answered after the focus moved", unpressed: true,
            sets: () => {
                GoToCases.keys(Niri, 52, 52);
                ostioles.keeps = false;
                ostioles.answers();
            },
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Report.said.includes("showed TURNSHOWN in the ostiole in window 51 and left it "
                    + "where it is, for his Go To: the focus moved since the press")
                && root.told.slice(root.pressed.told).join() === "unhosted TURNSHOWN heldBehind" },
        { address: "NAPSHOWN", path: "a cell parked here, woken by the press", wakes: true,
            sets: () => {
                root.slept("s-napped");
                node.after = { NAPSHOWN: { changed: [Object.assign(GoToCases.held(
                    Sessions.machine, "s-napped", "NAPSHOWN"), { told: "0000000000000001" })] } };
            },
            ends: (raised, spawned, named) => root.find("NAPSHOWN") !== undefined
                && root.opened("NAPSHOWN", raised, spawned, named)
                && !root.behind(spawned, named) && root.woke(["NAPSHOWN"])
                && root.unasked() },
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
                && root.unasked() },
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
                && node.steers.length === 7 && root.unasked() },
        { address: "WORDLESS", path: "a cell on another machine with no words to join it by",
            refused: "unjoined WORDLESS" },
        { address: "UNHELD", path: "a cell here that nothing holds", refused: "unopened UNHELD" },
        { address: "UNVIEWED", path: "a cell pi's host runs with no words to view it by",
            refused: "unhosted UNVIEWED hosted" },
        { address: "HELDNONE", path: "a cell held here that no ostiole answered for",
            ends: (raised, spawned, named) => root.opened("HELDNONE", raised, spawned, named)
                && Report.said.includes("showed HELDNONE in no ostiole, for his Go To: the "
                    + "ostiole of process 9002 said no-answer") },
        { address: "MOVEDNONE",
            path: "a cell held here, the focus moved before its ostioles were listed",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("MOVEDNONE", raised, spawned, named)
                && root.behind(spawned, named)
                && root.journal("MOVEDNONE") === "opened an ostiole on MOVEDNONE, held here, "
                + "left where it opened: the focus moved since the press"
                && root.told.slice(root.pressed.told).join() === "unhosted MOVEDNONE heldBehind"
                && ostioles.shows.length === root.pressed.shows },
        { address: "MOVEDREFUSED",
            path: "a cell pi's host runs here, the focus moved before its ostioles were listed",
            then: () => GoToCases.keys(Niri, 52, 52),
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned, named) => root.opened("MOVEDREFUSED", raised, spawned, named)
                && root.behind(spawned, named)
                && root.journal("MOVEDREFUSED") === "opened an ostiole on MOVEDREFUSED, held "
                + "here, left where it opened: the focus moved since the press"
                && ostioles.shows.length === root.pressed.shows },
        { address: "SEENREFUSED",
            path: "a cell pi's host runs here, its own viewer listed and the focus moved "
                + "before its ostioles were listed",
            then: () => {
                GoToCases.keys(Niri, 52, 52);
                root.lists(62, Sessions.viewerOf(root.find("SEENREFUSED").presence));
            },
            clears: () => GoToCases.keys(Niri, null, null),
            ends: (raised, spawned) => raised.length === 0 && spawned.length === 0
                && Report.said.includes("left the viewer of SEENREFUSED where it is, "
                + "window 62: the focus moved since the press")
                && ostioles.shows.length === root.pressed.shows },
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
        // The short patience it sets is what lets the check see a wait that outlives
        // its ask: every wait still standing takes the short patience as it is set and
        // fires inside the run, where the throw guard reads what it does. It is put
        // back after, with the address answering again, for the step that asks next.
        { address: "HUNGNEVER", path: "a cell held here that the one address never answers for",
            sets: () => {
                Sessions.ostiolePatience = 1000;
                ostioles.keeps = true;
            },
            twice: true,
            clears: () => {
                Sessions.ostiolePatience = root.asksFor;
                ostioles.keeps = false;
                ostioles.kept = [];
            },
            ends: (raised, spawned, named) => root.opened("HUNGNEVER", raised, spawned, named)
                && Sessions.ostioleTurning === "" && Sessions.ostiolePress === null
                && Report.said.includes("showed HUNGNEVER in no ostiole, for his Go To: those "
                    + "open were never listed") },
        { address: "UNTIEDSHOWN", path: "a cell held here with no ostiole in any window listed",
            sets: () => root.keep([root.terminals[2]]),
            ends: (raised, spawned, named) =>
                root.opened("UNTIEDSHOWN", raised, spawned, named)
                && Report.said.includes("showed UNTIEDSHOWN in no ostiole, for his Go To: none "
                    + "is open that the desk can tell") },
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
                && node.steers.length === 16 && node.steers[15] === "NAPNEXT wake" }
    ]
    property int step: -1
    // How much niri had been asked as the step's Go To was pressed, and
    // when that was.
    property var pressed: null

    // Which ostiole is chosen, by what the one address lists and the
    // desk's windows alone.
    function chosen() {
        const running = Ostioles.listed([GoToCases.ostiole(9001, 500, "LATELY"),
            GoToCases.ostiole(9002, 600, ""), { key: "window:9003", kind: "door", process: 9003,
                terminal: 700 }, Object.assign(GoToCases.ostiole(9004, 0, "AFLOAT"),
                { terminal: null }), GoToCases.ostiole(9005, 900, "REEF"),
            GoToCases.ostiole(9006, 900, "SHOAL"), GoToCases.ostiole(9007, 950, "ATOLL")]);
        Expect.expect("only a window the address lists in a terminal is an ostiole's",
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
        answersFor(one.address);
        (one.sets ?? (() => {}))();
        pressed = { acts: Niri.acts.length, spawns: Niri.spawns.length, at: Date.now(),
            lists: ostioles.lists, shows: ostioles.shows.length, told: told.length };
        if (one.unpressed === true)
            return;
        const napped = one.wakes === true ? Sessions.parkedAs(one.address) : null;
        const went = napped ? Sessions.wakeToGo(napped, find(one.address) ?? napped)
            : Sessions.goTo(find(one.address) ?? Sessions.parkedAs(one.address));
        if (one.refused !== undefined) {
            // Refused inside the press, while what pressed still listens:
            // an ostiole asked first answered that it went, and the
            // refusal came after, to nobody.
            Expect.expect(`Go To on ${one.path} is refused as it's pressed, no ostiole asked`,
                went === false && told.slice(pressed.told).join() === one.refused
                && Sessions.ostioleTurning === "",
                JSON.stringify([went, told.slice(pressed.told), Sessions.ostioleTurning]));
            return;
        }
        Expect.expect(`Go To on ${one.path} went`, went === true, String(went));
        // What a step changes once its press has answered, before the
        // node's answer to its wake is heard.
        (one.then ?? (() => {}))();
        if (one.twice === true) {
            // A second press while the ostiole is asked went too, and is
            // the press the first's road is judged by from then; that it
            // asked nothing again is read once the road has ended (ended).
            const first = Sessions.ostiolePress;
            const again = Sessions.goTo(find(one.address));
            Expect.expect(`a second Go To on ${one.path} went, the one press standing`,
                again === true && first !== null && Sessions.ostiolePress === first,
                JSON.stringify([again, first, Sessions.ostiolePress]));
        }
        if (one.atOnce === true)
            Expect.expect(`${one.path} is answered at once, no ostiole asked`, ended(one),
                said());
    }
    function ended(one) {
        if (one.refused !== undefined)
            return raises(pressed.acts).length + Niri.spawns.length - pressed.spawns === 0
                && unasked();
        // Pressed twice, the address was still asked to list those open once.
        return one.ends(raises(pressed.acts), Niri.spawns.slice(pressed.spawns),
            opens(pressed.acts)) === true
            && (one.twice !== true || ostioles.lists === pressed.lists + 1);
    }
    function said() {
        return JSON.stringify([Niri.acts.slice(pressed.acts), Niri.spawns.slice(pressed.spawns),
            node.steers, Report.said, ostioles.lists - pressed.lists,
            ostioles.shows.slice(pressed.shows), told.slice(pressed.told)]);
    }

    function check() {
        try {
            if (step < 0) {
                // The one address is waited for as the node's sessions are,
                // and after them, since it is the shell's sessions, begun as
                // they are first read, that connect to it: a press before it
                // greets the shell is told nothing answers there, and opens
                // what Go To opened before.
                if (!sessions.every(one => find(one.presence.addresses[0])
                    || Sessions.parkedAs(one.presence.addresses[0]))
                    || ostioles.greeted === 0)
                    return;
                chosen();
                Sessions.portalWords = entry;
                patience = Sessions.goToPatience;
                asksFor = Sessions.ostiolePatience;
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

    // The one address, stood in: an ostiole on LATELYSHOWN in the first
    // terminal, and the one used last, on no cell, in the second.
    OstiolesAt {
        id: ostioles

        active: true
        windows: [GoToCases.ostiole(9001, 500, "LATELYSHOWN"), GoToCases.ostiole(9002, 600, "")]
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
