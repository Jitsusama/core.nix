pragma ComponentBehavior: Bound
// Drives the launcher's Machines (modules/quickshell/launcher/Machines.qml)
// through Quickshell itself, over a stand-in for the realm's mycelium node
// serving its machines (kind `machine`, changes saying only what differs),
// with the launcher and pi's sessions stood in. Machines lists them this
// machine first, then those reached and those out of reach; a change to
// one machine makes its row alone again and keeps the others; a change
// while the launcher doesn't want Machines makes no row; and wanted again,
// only the machine that changed is made again, saying what it was told.
// Shut on Joel's shell, every node change made all four machines' rows
// again: 100 rows in four minutes, for nobody (2026-11-15). It exits 0
// once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "Watch.js" as Watch
import "launcher" as Launcher

ShellRoot {
    id: root

    property string waiting: "the first rows"

    // The launcher as Machines reads it: open, and wanting Machines' rows
    // while `wanting` says so, as Launcher.qml's wants does.
    QtObject {
        id: theLauncher

        property bool open: true
        property string typed: ""
        property var held: []
        property bool wanting: true

        function wants(source) {
            return wanting;
        }

        function afterFrame(then) {
            then();
        }
    }

    // A machine as the node serves it, by its name.
    function machine(name, fields) {
        return Object.assign({ key: `machine:${name}`, kind: "machine", name: name,
            state: "ready", system: "linux", os: "NixOS 26.11",
            measured_at: new Date().toISOString() }, fields);
    }
    readonly property var served: [
        machine("anchor", { here: true, model_name: "XPS 14" }),
        machine("skiff", { power: { on_battery: true, charge: 62 } }),
        machine("lantern", { system: "macos", os: "macOS 26.6.2",
            power: { on_battery: true, charge: 80 } }),
        machine("hermit", { state: "unreachable" })
    ]

    // The shell's watch, so the node can tell it more.
    property var watch: null

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/personal.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "mycelium",
                            state: "running" };
                    } else if (ask.ask === "watch" && ask.kind === "machine") {
                        root.watch = { socket: asked, id: ask.id };
                        answer = { id: ask.id, records: root.served };
                    } else {
                        answer = { id: ask.id, ok: true };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: Expect.fail(`never came: ${root.waiting}`)
    }

    Launcher.Machines {
        id: theMachines

        launcher: theLauncher
        settings: ({ name: "machines", realms: ["personal"] })
    }

    property var before: []
    property int counted: 0
    // When skiff is told measured next, a minute on, and its drawer as it
    // was asked before that.
    property string measuredNext: ""
    property var drawnBefore: null
    // When the change Machines wasn't wanted for was heard, so the case
    // gives it a moment to make what it would before counting.
    property real heardAt: 0

    function rows() {
        return theMachines.all;
    }
    function named(name) {
        return rows().find(row => row.name === name);
    }
    function made() {
        return theMachines.tally.rows - root.counted;
    }

    // Each case looks again as anything moves, until what it waits for
    // has come.
    Timer {
        running: true
        repeat: true
        interval: 20
        onTriggered: {
            try {
                root.step();
            } catch (error) {
                root.waiting = "a failure";
                Expect.fail(error.message);
            }
        }
    }

    function step() {
        if (root.waiting === "the first rows")
            first();
        else if (root.waiting === "skiff measured again")
            measuredAgain();
        else if (root.waiting === "skiff's change")
            skiffChanged();
        else if (root.waiting === "lantern's change, unwanted")
            unwanted();
        else if (root.waiting === "lantern's row, wanted again")
            wantedAgain();
    }

    // Every machine, this one first, then those reached by name, then the
    // one out of reach.
    function first() {
        if (root.watch === null || rows().length < 4)
            return;
        root.waiting = "skiff measured again";
        Expect.expect("this machine first, then reached, then out of reach",
            rows().map(row => row.name).join(" ") === "anchor lantern skiff hermit",
            rows().map(row => row.name).join(" "));
        // Each row's drawer waits to be asked for: this machine's and
        // another's give the machine's own, the same one asked again, and
        // stepping into another reads its figures from it.
        const drawers = ["anchor", "skiff"].map(name => {
            const row = named(name);
            const drawn = typeof row.drawer === "function" ? row.drawer() : null;
            return [typeof row.drawer, drawn?.title, drawn !== null && row.drawer() === drawn];
        });
        const stepped = named("skiff").verbs().map(row => row.name);
        const facts = named("skiff").drawer().facts.map(fact => fact.label);
        Expect.expect("a row's drawer is worked out as it's asked for, and a step in reads its"
            + " figures from it", JSON.stringify(drawers) === JSON.stringify([
                ["function", "anchor", true], ["function", "skiff", true]]) && facts.length > 0
            && JSON.stringify(stepped.slice(0, facts.length)) === JSON.stringify(facts),
            JSON.stringify([drawers, facts, stepped]));
        // Start a Session Here, which another machine's row holds, names no folder,
        // so its node begins it at that machine's home: it named this machine's home
        // on every machine, a folder a room hasn't (a council on #9399, 10 Dec).
        const startHere = () => named("skiff").verbs()
            .find(row => row.name === "Start a Session Here");
        startHere().run();
        Expect.expect("a session started on another machine names no folder, asks its realm's"
            + " node, and with one realm linked notes nothing",
            JSON.stringify(Sessions.startedOn) === JSON.stringify(["skiff", "", "",
                { among: "personal" }]) && startHere().note === "",
            JSON.stringify([Sessions.startedOn, startHere().note]));
        // With two realms linked its note is the realm it starts in, its
        // machine's, and the start is handed what the row showed as his
        // Return took it, by which it says he chose that realm
        // (Sessions.qml's chose).
        Sessions.draws = true;
        const press = { noted: "personal" };
        const drawing = startHere();
        drawing.run(press);
        Expect.expect("with two realms linked Start a Session Here says its machine's realm, and"
            + " hands the start the press it was run with",
            drawing.note === "personal" && Sessions.startedOn[3].among === "personal"
            && Sessions.startedOn[3].press === press,
            JSON.stringify([drawing.note, Sessions.startedOn]));
        Sessions.draws = false;
        // The drawer goes by kind, so a row holding one and never saying
        // it's a thing never shows it: another machine's didn't, from the
        // day the place was made (a council on #9232, 9 Dec).
        const things = rows().map(row => row.thing === true && typeof row.drawer === "function");
        Expect.expect("each row says it's a thing, so the drawer it holds is shown",
            JSON.stringify(things) === JSON.stringify([true, true, true, true]),
            JSON.stringify(things));
        // A row is made with no drawer worked out: a machine no node
        // lists, counting each reading of its disk, which only a drawer
        // says, is read by none until its drawer is asked for.
        let read = 0;
        const ghost = machine("ghost", { disk_band: "healthy", disk_free: 2 ** 30 });
        Object.defineProperty(ghost, "disk", { enumerable: true, get: () => {
                read += 1;
                return 2 ** 32;
            } });
        const place = theMachines.placeNow([]);
        const ghostRow = theMachines.made(ghost, place, theMachines.rowSays(ghost, place));
        const unasked = read;
        ghostRow.drawer();
        Expect.expect("a row is made with no drawer worked out, which waits to be asked for",
            unasked === 0 && read > 0, JSON.stringify([unasked, read]));
        // Skiff measured again, a minute on, which nothing its row says
        // tells of.
        root.before = rows().slice();
        root.counted = theMachines.tally.rows;
        root.drawnBefore = named("skiff").drawer();
        root.measuredNext = new Date(Date.now() + 60000).toISOString();
        Watch.tell(root.watch, { changed: [{ key: "machine:skiff", kind: "machine",
                    measured_at: root.measuredNext }] });
    }

    // Measured again with nothing its row says moved, skiff's row stands,
    // no row made, and its drawer, asked again, says the new measuring.
    function measuredAgain() {
        if (!theMachines.records.some(record => record.name === "skiff"
            && record.measured_at === root.measuredNext))
            return;
        root.waiting = "skiff's change";
        const skiff = named("skiff");
        const drawn = skiff.drawer();
        const measured = one => one.facts.find(fact => fact.label === "Measured")?.value;
        Expect.expect("measured again, skiff's row stands and no row is made",
            skiff === root.before[2] && made() === 0, `${made()} rows`);
        Expect.expect("its drawer, asked again, says the machine as it's measured now",
            drawn !== root.drawnBefore && measured(drawn) !== measured(root.drawnBefore)
            && skiff.drawer() === drawn,
            JSON.stringify([measured(root.drawnBefore), measured(drawn)]));
        Watch.tell(root.watch, { changed: [{ key: "machine:skiff", kind: "machine",
                    power: { on_battery: true, charge: 55 } }] });
    }

    // The node tells skiff's charge anew: its row alone is made again,
    // saying it, and every other row is kept as it was.
    function skiffChanged() {
        const skiff = named("skiff");
        if (!skiff || !skiff.side.includes("55"))
            return;
        root.waiting = "lantern's change, unwanted";
        Expect.expect("the order kept", rows().map(row => row.name).join(" ")
            === "anchor lantern skiff hermit", rows().map(row => row.name).join(" "));
        Expect.expect("skiff's row made again", skiff !== root.before[2], skiff.side);
        for (const name of ["anchor", "lantern", "hermit"]) {
            Expect.expect(`${name}'s row kept as skiff changed`,
                named(name) === root.before.find(row => row.name === name), "made anew");
        }
        Expect.expect("one row made as one machine changed", made() === 1, `${made()} rows`);
        const charge = skiff.drawer().facts.find(fact => fact.label === "Charge")?.value ?? "";
        Expect.expect("the row made again draws the machine as it changed",
            charge.includes("55"), charge);
        root.before = rows().slice();
        root.counted = theMachines.tally.rows;
        theLauncher.wanting = false;
        Watch.tell(root.watch, { changed: [{ key: "machine:lantern", kind: "machine",
                    power: { on_battery: true, charge: 41 } }] });
    }

    Connections {
        target: theMachines

        function onHeldByChanged() {
            if (root.waiting === "lantern's change, unwanted" && root.heardAt === 0)
                root.heardAt = Date.now();
        }
    }

    // Unwanted, lantern's change makes no row, however long it's given.
    function unwanted() {
        if (root.heardAt === 0 || Date.now() - root.heardAt < 300)
            return;
        root.waiting = "lantern's row, wanted again";
        Expect.expect("no row made while Machines isn't wanted", made() === 0,
            `${made()} rows`);
        theLauncher.wanting = true;
    }

    // Wanted again, lantern's row is made again, saying its new charge,
    // and the rest are kept.
    function wantedAgain() {
        const lantern = named("lantern");
        if (!lantern || !lantern.side.includes("41"))
            return;
        root.waiting = "the end";
        Expect.expect("lantern's row made again", lantern !== root.before[1], lantern.side);
        for (const name of ["anchor", "skiff", "hermit"]) {
            Expect.expect(`${name}'s row kept as Machines was wanted again`,
                named(name) === root.before.find(row => row.name === name), "made anew");
        }
        Expect.expect("one row made as it was wanted again", made() === 1, `${made()} rows`);
        Qt.callLater(() => Qt.exit(0));
    }
}
