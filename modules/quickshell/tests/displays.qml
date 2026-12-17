pragma ComponentBehavior: Bound
// Drives the launcher's Screens (modules/quickshell/launcher/Displays.qml)
// through Quickshell itself, over a stand-in for the windows daemon
// serving a panel's and a monitor's rows ready, each holding its connector
// and how it stands but no record of niri's, as modules/windows'
// screens.rs does. Screens draws each row as it's served, and offers
// Windows the screens laid out; a change to the monitor's row makes its
// row again and keeps the panel's; a screen's Return asks the daemon the act it
// serves, and niri nothing; "brightness 40" says the share the served
// Brightness holds; and the place's :set line is the one served on the
// summary, each option saying how it stands and asking what its way
// serves, a share typed as a Brightness level asks, a switch only the
// way it doesn't stand; its work as the launcher opens is felt by its
// name, giving what it gives and throwing what it throws; and a share the
// daemon refuses is said in the journal, as displays-heard.sh reads it.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
// Long because its cases are steps of one walk over the one stand-in
// daemon, each beginning from the rows the last left served and where it
// left the launcher, so a part split off would serve and walk there again.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import KeyTimes
import "launcher" as Launcher
import "Expect.js" as Expect
import "KeyActs.js" as KeyActs

ShellRoot {
    id: root

    property string waiting: "the screens served"

    function screens() {
        return displays.all.filter(row => String(row.key).startsWith("display:"));
    }

    QtObject {
        id: theLauncher

        property bool open: false
        readonly property var sources: []
        readonly property var terminalSees: ({ walked: [], listed: [] })
        // What Seen.js reads of the open launcher: nothing answered,
        // stepped into, found or placed, so the lights stay unwatched.
        readonly property var answer: null
        readonly property var held: []
        readonly property var matches: []
        readonly property var placed: []
        readonly property string typed: ""
        // Whether it records spans, and those it has, as Launcher.qml's
        // feltSpan does while an opening is felt.
        property bool spansHeard: false
        property var spans: []
        function feltSpan(name, from) {
            spans = spans.concat([{ name, from, to: KeyTimes.now() }]);
        }
    }

    // A screen's row as the windows daemon serves it, wrapped as the
    // ready-rows crate's Kept wraps each, holding no record of niri's.
    function screen(name, said, order, lit) {
        const key = `row:displays:display:${name}`;
        const act = lit ? { key: "displays:focus", ask: { ask: "screen", do: "focus",
            output: name } } : { key: "verb:display-on", ask: { ask: "screen", do: "on",
            output: name } };
        return { key: key, kind: "row", row: {
            key: key, thing: `display:${name}`, place: "displays", kind: "screen",
            order: order, name: said, glyph: "display", hue: "machine", depth: 0,
            side: lit ? [] : [{ said: "off" }],
            note: lit ? "2880 \u00d7 1800 \u00b7 60 Hz \u00b7 scale 2\u00d7" : "off",
            held: { output: name, standing: lit ? "lit" : "off", lights: name === "eDP-1" && lit },
            drawer: name === "eDP-1" && lit ? root.panelDrawer : undefined,
            acts: [act]
        } };
    }

    // The panel's drawer as light.rs serves it, each fact saying its part
    // beside a name worded other than the vocabulary's, so only a part
    // read by what it is is found.
    readonly property var panelDrawer: ({ eyebrow: "Screen", title: "Built-in Screen",
        facts: [{ name: "Lightness", part: "brightness", said: "50%" },
            { name: "Around", part: "room", said: "312 lx" }] })

    readonly property var sleep: ({ key: "row:displays:sleep", kind: "row", row: {
            key: "row:displays:sleep", thing: "displays:sleep", place: "displays",
            kind: "action", order: 3072, name: "Turn Every Screen Off", glyph: "displayOff",
            hue: "action", depth: 0, side: [], note: "a key wakes them",
            acts: [{ key: "displays:sleep", ask: { ask: "screen", do: "sleep" } }]
        } })

    // The panel's Brightness at `share`, a level inside it and its Room
    // Light, as light/brightness.rs and light/room.rs serve them, each
    // ordered as the ready-rows crate's Kept orders every row.
    function brightness(share) {
        return { key: "row:displays:setting:eDP-1:brightness", kind: "row", row: {
            key: "row:displays:setting:eDP-1:brightness",
            thing: "displays:eDP-1:brightness", place: "displays", kind: "setting",
            order: 1025, name: "Brightness", glyph: "brightness", hue: "machine",
            parent: "row:displays:display:eDP-1", depth: 1,
            side: [{ said: `${share}%` }], note: "", held: { share: share },
            graph: { shape: "bar", values: [share / 100], warn: false },
            acts: [{ key: "verb:more", step: "rows" }]
        } };
    }
    readonly property var room: ({ key: "row:displays:room:eDP-1", kind: "row",
        row: {
            key: "row:displays:room:eDP-1", thing: "displays:eDP-1:room",
            place: "displays", kind: "fact", order: 1027, name: "Room Light",
            glyph: "room", hue: "machine", parent: "row:displays:display:eDP-1", depth: 1,
            side: [{ said: "312 lx" }], note: "", acts: []
        } })
    // The Room Light saying `said`: an ellipsis through a look's first
    // second, while its lux is still to come (modules/windows,
    // light/room.rs).
    function roomSaying(said) {
        return { key: room.key, kind: "row",
            row: Object.assign({}, room.row, { side: [{ said: said }] }) };
    }
    // The row screens/answers.rs serves behind "room light"'s answer,
    // its part saying `said`: it says what its part does, and copies it
    // but where that is an ellipsis.
    function roomAnswering(said) {
        return { key: "row:displays:answer:room:eDP-1", kind: "row", row: {
            key: "row:displays:answer:room:eDP-1", thing: "displays:answer:room:eDP-1",
            place: "displays", kind: "fact", order: 4002, name: "Built-in Screen", glyph: "",
            hue: "machine", parent: "row:displays:answer:room", depth: 1,
            side: [{ said: said }], held: { output: "eDP-1", part: "row:displays:room:eDP-1" },
            acts: said === "\u2026" ? [] : [{ key: "verb:copy", copy: said }]
        } };
    }
    readonly property var level: ({ key: "row:displays:choice:eDP-1:brightness-50",
        kind: "row", row: {
            key: "row:displays:choice:eDP-1:brightness-50",
            thing: "verb:display-brightness-50", place: "displays", kind: "choice",
            order: 1026, name: "50%", glyph: "brightness", hue: "action",
            parent: "row:displays:setting:eDP-1:brightness", depth: 2, side: [], note: "",
            held: { fill: { n: 50 } },
            acts: [{ key: "displays:brightness:level",
                ask: { ask: "light", do: "brightness", share: 50 } }]
        } })

    // The Warmth, Screens' own beside the screens, as light/warmth.rs
    // serves it, with its Night Light inside it, off, and no Follow the
    // Room, as with the lid shut.
    readonly property var warmth: ({ key: "row:displays:warmth", kind: "row", row: {
            key: "row:displays:warmth", thing: "displays:warmth", place: "displays",
            kind: "warmth", order: 2560, name: "Warmth", glyph: "warmth", hue: "machine",
            depth: 0, side: [{ said: "6,500 K" }], note: "the screen's own white",
            acts: [{ key: "verb:more", step: "rows" }]
        } })
    readonly property var nightLight: ({ key: "row:displays:switch:night-light", kind: "row",
        row: {
            key: "row:displays:switch:night-light", thing: "displays:night-light",
            place: "displays", kind: "switch", order: 2561, name: "Night Light",
            glyph: "nightLight", hue: "machine", parent: "row:displays:warmth", depth: 1,
            side: [{ said: "off" }], held: { on: false },
            acts: [{ key: "displays:night-light",
                ask: { ask: "light", do: "night-light", on: true } }]
        } })

    // A screen's Scale, as settings.rs serves it inside the screen, and
    // the row screens/answers.rs serves for it behind "screen scale"'s
    // answer, the monitor's first as though it were focused.
    function scale(output, said, order) {
        return { key: `row:displays:setting:${output}:scale`, kind: "row", row: {
            key: `row:displays:setting:${output}:scale`, thing: `displays:${output}:scale`,
            place: "displays", kind: "setting", order: order, name: "Scale", glyph: "",
            hue: "machine", parent: `row:displays:display:${output}`, depth: 1,
            side: [{ said: said }], note: "", acts: [{ key: "verb:copy", copy: said }]
        } };
    }
    function answering(output, name, said, order) {
        return { key: `row:displays:answer:scale:${output}`, kind: "row", row: {
            key: `row:displays:answer:scale:${output}`, thing: `displays:answer:scale:${output}`,
            place: "displays", kind: "fact", order: order, name: name, glyph: "",
            hue: "machine", parent: "row:displays:answer:scale", depth: 1,
            side: [{ said: said }], held: { output: output,
                part: `row:displays:setting:${output}:scale` },
            acts: [{ key: "verb:copy", copy: said }]
        } };
    }

    // How many screens there are, as screens.rs's summary serves it beside
    // the rows, worded unlike the shell would, so what's said is the served,
    // and the place's :set line as screens/line.rs serves it there: the
    // Brightness at `share`, its row saying `said`, the Night Light off and
    // Follow the Room on, which no row here serves, so only what's served
    // on the line offers it; and the panel holding the light, as
    // screens.rs's light serves it there, its Room Light's note worded
    // unlike its row's, so what the light says is the served.
    function summaryAt(share, said = `${share}%`) {
        return { key: "summary:displays", kind: "summary",
            summary: { place: "displays", count: 2, on: 2, said: "both screens" },
            light: { row: "row:displays:display:eDP-1",
                said: [[said, ""], ["312 lx", "around the screen"]] },
            line: {
                screens: { kind: "switch", now: true,
                    ways: { off: { row: "row:displays:sleep", act: "displays:sleep" } } },
                brightness: { kind: "number", least: 0, most: 100, now: share, said: said,
                    ask: { ask: "light", do: "brightness" } },
                nightlight: { kind: "switch", now: false,
                    ways: { on: { ask: { ask: "light", do: "night-light", on: true } } } },
                warmth: { kind: "switch", now: true, ways: { off: { ask: { ask: "light",
                    do: "follow-the-room", follows: false } } } }
            } };
    }

    // The shell's watch, so the stand-in can tell it more, the kinds it
    // watched, and the acts it was asked of a screen and of its light.
    property var watch: null
    property var watched: []
    property var acted: []
    property var lit: []

    function tell(records) {
        root.watch.socket.write(`${JSON.stringify({ id: root.watch.id, changed: records })}\n`);
        root.watch.socket.flush();
    }

    // A stand-in for the windows daemon: hello, a watch of the displays'
    // rows answered whole, and an act on a screen done once it's kept.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/windows.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "windows",
                            state: "answering" };
                    } else if (ask.ask === "watch") {
                        root.watch = { socket: asked, id: ask.id };
                        root.watched = [].concat(ask.kind ?? []);
                        answer = { id: ask.id, records: [root.summaryAt(50),
                            root.screen("eDP-1", "Built-in Screen", 1024, true),
                            root.screen("DP-1", "Dell Inc. U2723QE", 2048, true), root.sleep,
                            root.brightness(50), root.level, root.room, root.warmth,
                            root.nightLight, root.scale("eDP-1", "2\u00d7", 1030),
                            root.scale("DP-1", "1.5\u00d7", 2050),
                            root.answering("DP-1", "Dell Inc. U2723QE", "1.5\u00d7", 4000),
                            root.answering("eDP-1", "Built-in Screen", "2\u00d7", 4001),
                            root.roomAnswering("312 lx")] };
                    } else if (ask.ask === "screen" && ask.option === root.refusedOption) {
                        answer = { id: ask.id, error: { code: "unknown-option",
                            said: "DP-1 Harbour takes no such" } };
                    } else if (ask.ask === "screen") {
                        root.acted = root.acted.concat([ask]);
                        answer = { id: ask.id, done: true };
                    } else if (ask.ask === "light" && ask.share === root.refusedShare) {
                        // Refused in the daemon's words, which name a screen,
                        // then the share changed on the watch, after it on
                        // the one connection, so the refusal is read first.
                        root.refusedOnWatch = root.watch?.socket === asked;
                        asked.write(`${JSON.stringify({ id: ask.id, error: { code: "unread",
                            said: "couldn't dim DP-1 Harbour" } })}\n`);
                        root.tell([root.summaryAt(root.refusedShare)]);
                        return;
                    } else if (ask.ask === "light") {
                        root.lit = root.lit.concat([ask]);
                        answer = { id: ask.id, done: true };
                    } else {
                        answer = { id: ask.id, ok: true };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    Launcher.Displays {
        id: displays

        launcher: theLauncher
        settings: ({ name: "Screens" })
    }

    // Sources with a binding of their own on the launcher's open, as every
    // source's `drawn` was, beside one on `launcherOpen`, as it is now, and
    // one that reads `wanted`, as a source's rows do: the first reads the
    // launcher's open first, the second `wanted`.
    Component {
        id: drawnFirst

        Launcher.Provider {
            readonly property bool direct: launcher?.open === true
            readonly property bool drawn: launcherOpen
            readonly property bool rows: wanted
        }
    }
    Component {
        id: wantedFirst

        Launcher.Provider {
            readonly property bool rows: wanted
            readonly property bool direct: launcher?.open === true
            readonly property bool drawn: launcherOpen
        }
    }

    // A source whose binding needs more of the launcher than its open to
    // hold, asked as sources ask it, and counting each time it's worked
    // out. It reads the launcher's row open or shut, so it's worked out
    // again whenever the launcher's own handler moves that.
    Component {
        id: besides

        Launcher.Provider {
            readonly property var worked: ({ times: 0 })
            readonly property bool direct: launcher?.open === true
            readonly property string drawn: {
                worked.times += 1;
                const row = launcher.row;
                return openHere() ? row : "none";
            }
            readonly property bool rows: wanted
        }
    }

    // A source with a binding on the steps held below it, asked as a
    // binding asks them, beside one on the launcher's open and one on
    // `wanted`.
    Component {
        id: heldBelow

        Launcher.Provider {
            readonly property bool direct: launcher?.open === true
            readonly property var worked: ({ times: 0 })
            readonly property string keys: {
                worked.times += 1;
                return heldKeysHere().join(" ");
            }
            readonly property bool rows: wanted
        }
    }

    // A launcher that wants a source's rows only while it's open, as the
    // launcher's own `wants` reads its `open`, and whose own handler, run
    // before any source hears, moves its row as it opens and as it shuts,
    // as the launcher's moves what it holds, and the steps it holds as it
    // opens and as it shuts, once given some to enter with or to leave.
    QtObject {
        id: openWants

        property bool open: false
        property string row: "other"
        property var held: []
        property var enters: null
        property var leaves: null

        onOpenChanged: {
            row = open ? "first" : "other";
            if (open && enters !== null)
                held = enters;
            if (!open && leaves !== null)
                held = leaves;
        }

        function wants(source) {
            return open && !source.asleep;
        }
    }

    // Each change of Screens' `launcherOpen`, as anything bound to it hears it:
    // when, what it was, and how many spans the launcher had noted by then.
    property var openedHeard: []
    Connections {
        target: displays

        function onLauncherOpenChanged() {
            root.openedHeard.push({ at: KeyTimes.now(), open: displays.launcherOpen,
                noted: theLauncher.spans.length });
        }
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: Expect.fail(`never came: ${root.waiting}`)
    }

    property var first: []
    property string made: ""

    // Each case waits for what it needs to have been heard.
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
        if (waiting === "the screens served" && screens().length === 2)
            served();
        else if (waiting === "the monitor's change" && monitorChanged())
            changedHere();
        else if (waiting === "the act" && acted.length === 1)
            done();
        else if (waiting === "the share unread"
            && displays.servedBrightness?.said === "not read yet")
            unread();
        else if (waiting === "the share moved" && displays.servedBrightness?.share === 80)
            shareMoved();
        else if (waiting === "the room unsaid"
            && displays.answer("room light")?.headline === "\u2026")
            roomUnsaid();
        else if (waiting === "the room said"
            && displays.answer("room light")?.headline === "298 lx")
            roomSaid();
        else if (waiting === "the monitor lit again" && displays.spotsStamp !== made)
            brightened();
        else if (waiting === "the shares asked" && lit.length === 3)
            asked();
        else if (waiting === "the refusal read"
            && displays.servedBrightness?.share === refusedShare)
            refused();
        else if (waiting === "the late refusals" && laterHeard.length === 2)
            laterRefused();
    }

    // Each row is drawn as it's served, the panel first, and Turn Every
    // Screen Off after them.
    function served() {
        first = screens();
        Expect.expect("each screen named as it's served",
            first.map(row => row.name).join(", ") === "Built-in Screen, Dell Inc. U2723QE",
            first.map(row => row.name).join(", "));
        Expect.expect("and what it runs as its note",
            first[0].note === "2880 \u00d7 1800 \u00b7 60 Hz \u00b7 scale 2\u00d7", first[0].note);
        Expect.expect("Windows is offered each screen laid out, by its connector",
            JSON.stringify(displays.lit) === '[{"name":"eDP-1"},{"name":"DP-1"}]',
            JSON.stringify(displays.lit));
        // Its connector is among the words it's found by, made ready as the
        // launcher's search reads them (Launcher.qml's hiddenWords).
        Expect.expect("each screen is found by its connector",
            first[1].keywords?.text === "DP-1", JSON.stringify(first[1].keywords));
        Expect.expect("the Warmth stands beside them, Turn Every Screen Off after it",
            displays.all[2]?.key === "displays:warmth" && displays.all[3]?.key === "displays:sleep",
            displays.all.map(row => row.key).join(", "));
        Expect.expect("the screens' summary is watched beside their rows",
            watched.includes("summary"), JSON.stringify(watched));
        Expect.expect("Screens counts its screens as the summary says",
            displays.counted() === "both screens", displays.counted());
        Expect.expect("\"screen warmth\" says the Warmth beside the screens",
            displays.warmthAnswer()?.headline === "6,500 K",
            JSON.stringify(displays.warmthAnswer()?.headline));
        // What a part answers is the first screen the daemon serves for it,
        // the rest listed below, none placed among the screens.
        const scaled = displays.answer("screen scale");
        const below = (scaled?.rows ?? []).map(row => `${row.name} ${row.side}`).join();
        Expect.expect("\"screen scale\" says the first served screen's, named, the rest below",
            scaled?.headline === "1.5\u00d7" && scaled?.note === "Dell Inc. U2723QE"
                && below === "Built-in Screen 2\u00d7",
            JSON.stringify([scaled?.headline, scaled?.note, scaled?.rows.map(row => row.name)]));
        Expect.expect("no answer's row stands among the place's",
            displays.all.every(row => !String(row.key).includes("answer")),
            displays.all.map(row => row.key).join(", "));
        waiting = "the monitor's change";
        tell([screen("DP-1", "Dell Inc. U2723QE", 2048, false)]);
    }

    function monitorChanged() {
        const monitor = screens().find(row => row.key === "display:DP-1");
        return monitor !== undefined && monitor !== first[1];
    }

    // The monitor's row told off makes its row again and keeps the panel's;
    // then its Return asks the daemon to turn it on.
    function changedHere() {
        const now = screens();
        Expect.expect("the panel's row, unchanged, is the one it was", now[0] === first[0], "");
        Expect.expect("the monitor told off says so and offers to turn it on",
            now[1].side === "off" && now[1].verb !== first[1].verb,
            JSON.stringify({ side: now[1].side, verb: now[1].verb }));
        Expect.expect("and Windows no longer offers it to move a window to",
            JSON.stringify(displays.lit) === '[{"name":"eDP-1"}]', JSON.stringify(displays.lit));
        waiting = "the act";
        now[1].run();
    }

    function done() {
        Expect.expect("turning it on asked the daemon to turn that one on",
            JSON.stringify(acted.map(ask => [ask.do, ask.output])) === '[["on","DP-1"]]',
            JSON.stringify(acted));
        Expect.expect("and niri nothing", Niri.asked.length === 0, JSON.stringify(Niri.asked));
        // The summary says the panel's row holds the Brightness, which the
        // daemon serves inside it at the share it read.
        Expect.expect("the summary says the panel holds the Brightness, served at its share",
            displays.backlitKey === "row:displays:display:eDP-1"
                && displays.servedBrightness?.share === 50,
            JSON.stringify([displays.backlitKey, displays.servedBrightness]));
        Expect.expect("its drawer's Brightness is found by its part, whatever it's worded",
            displays.brightnessServed(displays.backlitKey) === "50%",
            JSON.stringify(displays.brightnessServed(displays.backlitKey)));
        Expect.expect("what the light says is what the summary serves",
            displays.lightSaid === JSON.stringify([["50%", ""], ["312 lx", "around the screen"]]),
            displays.lightSaid);
        waiting = "the share unread";
        tell([summaryAt(null, "not read yet")]);
    }

    // While the line says the share isn't read, "brightness 40" says so
    // and :set brightness no share; then only the line moves, so the share
    // said is the line's, not the Brightness row's.
    function unread() {
        Expect.expect("while it isn't read, the Brightness served says no share",
            displays.servedBrightness?.share === null,
            JSON.stringify(displays.servedBrightness));
        Expect.expect("and \"brightness 40\" says it isn't read yet, as the line does",
            displays.setTo(40)?.note === "not read yet",
            JSON.stringify(displays.setTo(40)?.note));
        waiting = "the share moved";
        tell([summaryAt(80)]);
    }

    // The share it moves to is what :set brightness and "brightness 40"
    // say it is now; then the monitor lights again.
    function shareMoved() {
        Expect.expect(":set brightness says the share served",
            displays.setOptions.brightness?.now() === 80,
            JSON.stringify(displays.setOptions.brightness?.now()));
        Expect.expect("and \"brightness 40\" says it's at that share now",
            displays.setTo(40)?.note.includes("80") === true,
            JSON.stringify(displays.setTo(40)?.note));
        waiting = "the room unsaid";
        tell([roomSaying("\u2026"), roomAnswering("\u2026")]);
    }

    // The Room Light says an ellipsis through a look's first second, its
    // lux still to come though the Brightness is read. Asked by its word
    // then, it is still being asked, and what Return and Ctrl+Y put for
    // it (KeyActs.answerPut, the launcher's one rule for both) is
    // nothing, though it shows the ellipsis; once its lux is said it
    // answers that, and puts it.
    function roomUnsaid() {
        const unsaid = displays.answer("room light");
        Expect.expect("\"room light\" over a lux still to come is being asked, the Brightness read",
            unsaid?.asking === true && displays.servedBrightness?.share === 80,
            JSON.stringify([unsaid?.asking, unsaid?.headline, displays.servedBrightness]));
        Expect.same("and Return puts nothing for it, which shows an ellipsis",
            [unsaid === null ? "no answer" : KeyActs.answerPut(unsaid), unsaid?.headline],
            ["", "\u2026"]);
        waiting = "the room said";
        tell([roomSaying("298 lx"), roomAnswering("298 lx")]);
    }

    function roomSaid() {
        const said = displays.answer("room light");
        Expect.expect("and once its lux is said it answers that, asked no longer",
            said?.asking === false && said?.headline === "298 lx",
            JSON.stringify([said?.asking, said?.headline]));
        Expect.same("and Return puts its lux",
            said === null ? "no answer" : KeyActs.answerPut(said), "298 lx");
        made = displays.spotsStamp;
        waiting = "the monitor lit again";
        tell([screen("DP-1", "Dell Inc. U2723QE", 2048, true)]);
    }

    // "brightness 40" typed and :set brightness=45 each ask the windows
    // daemon what the line serves for the Brightness, at the share typed;
    // :set nonightlight, the Night Light off already, asks nothing, and
    // :set nightlight what the line serves for on. :set warmth is offered
    // as the line serves it, standing on, though no row here serves Follow
    // the Room, and :set warmth, on already, asks nothing.
    function brightened() {
        Expect.expect("the : line offers the options the summary serves, and only those",
            JSON.stringify(Object.keys(displays.setOptions).sort())
                === '["brightness","nightlight","screens","warmth"]',
            JSON.stringify(Object.keys(displays.setOptions)));
        Expect.expect(":set nightlight says the Night Light stands off",
            displays.setOptions.nightlight?.now() === false, "");
        Expect.expect("and :set warmth stands on as served",
            displays.setOptions.warmth?.now() === true, "");
        waiting = "the shares asked";
        displays.setTo(40).run();
        displays.setOptions.brightness.set(45);
        displays.setOptions.nightlight.set(false);
        displays.setOptions.warmth.set(true);
        displays.setOptions.nightlight.set(true);
    }

    function asked() {
        Expect.expect("each share typed and the night light asked the daemon as its row does",
            JSON.stringify(lit.map(ask => [ask.do, ask.share ?? ask.on]))
                === '[["brightness",40],["brightness",45],["night-light",true]]',
            JSON.stringify(lit));
        Expect.expect("and no level was drawn asking", acted.length === 1, JSON.stringify(acted));
        felt();
        waiting = "the refusal read";
        displays.setTo(refusedShare).run();
    }

    // A share the daemon refuses, asked with no : line to take its why, is
    // said in the journal, which displays-heard.sh reads: with reports off,
    // by its code and how many letters, not the screen the words name.
    readonly property int refusedShare: 33
    property bool refusedOnWatch: false

    function refused() {
        Expect.expect("the refusal came on the watch's own connection", refusedOnWatch, "");
        waiting = "the late refusals";
        const heard = (why, failed, code) => {
            laterHeard = laterHeard.concat([{ why, failed, code }]);
        };
        displays.brighten(refusedShare, heard);
        displays.lineAsk({ name: "DP-1" }, refusedOption, "on", heard);
    }

    // A refusal the : line takes, a share or a screen's option, goes to its
    // `later` with the daemon's words and its code, quoted as the journal
    // says one (ActsSaid.codeShown), so the launcher's line can say the
    // code whatever the reports setting (Launcher.qml's commandSetSteps,
    // SetWords.later).
    readonly property string refusedOption: "refused-here"
    property var laterHeard: []

    function laterRefused() {
        const said = laterHeard.map(one => `${one.why} ${one.failed} ${one.code}`).sort();
        Expect.expect("each refusal reaches the line's later with its words and its code",
            JSON.stringify(said) === JSON.stringify(["DP-1 Harbour takes no such true "
                + '"unknown-option"', 'couldn\'t dim DP-1 Harbour true "unread"']),
            JSON.stringify(said));
        waiting = "done";
        Qt.exit(0);
    }

    // A source's work as the launcher opens is felt by the source's name,
    // so an opening's stall says which held it (Provider.qml's feltOpening).
    function felt() {
        // A source made as the launcher makes its own, its launcher given as
        // it's made, turns what it binds to `launcherOpen` where its own
        // binding on the launcher's open turns, opening and shutting: before
        // `wanted` in a source that reads it first, after in one that reads
        // `wanted` first. Written by a handler, it turned after `wanted` in
        // both, and the first's rows were wanted before its `drawn` turned.
        const order = shape => {
            const told = [];
            const made = shape.createObject(root, { settings: { name: "made" },
                launcher: openWants });
            made.drawnChanged.connect(() => told.push(`drawn ${made.drawn}`));
            made.wantedChanged.connect(() => told.push(`wanted ${made.wanted}`));
            made.directChanged.connect(() => told.push(`direct ${made.direct}`));
            openWants.open = true;
            openWants.open = false;
            made.destroy();
            return told.join(", ");
        };
        const first = order(drawnFirst);
        Expect.expect("a source that reads the launcher's open first follows it before wanted",
            first === "direct true, drawn true, wanted true, direct false, "
                + "drawn false, wanted false",
            first);
        const second = order(wantedFirst);
        Expect.expect("and one that reads wanted first follows it after",
            second === "wanted true, direct true, drawn true, wanted false, "
                + "direct false, drawn false",
            second);
        // One waiting its turn to wake in a kept opening follows the open
        // only as the launcher wakes it, before its rows are wanted, and
        // shuts at once as ever; shut before its turn, it hears nothing.
        const woken = shape => {
            const told = [];
            const made = shape.createObject(root, { settings: { name: "made" },
                launcher: openWants, followsOpen: false, asleep: true });
            made.drawnChanged.connect(() => told.push(`drawn ${made.drawn}`));
            made.wantedChanged.connect(() => told.push(`wanted ${made.wanted}`));
            const turn = waits => {
                told.push(waits ? "waits" : "woken");
                made.followsOpen = !waits;
                made.asleep = waits;
            };
            openWants.open = true;
            turn(false);
            openWants.open = false;
            turn(true);
            openWants.open = true;
            openWants.open = false;
            turn(false);
            made.destroy();
            return told.join(", ");
        };
        const late = [woken(drawnFirst), woken(wantedFirst)];
        const follows = "woken, drawn true, wanted true";
        Expect.expect("a source waiting its turn follows the open only once told to, or never",
            late[0] === `${follows}, drawn false, wanted false, waits, woken`
                && late[1] === `${follows}, wanted false, drawn false, waits, woken`,
            late.join("; "));
        // A binding that needs more than the open to hold says shut as the
        // launcher does, though the launcher's own handler moved its row
        // first: it never draws the row moved to, as it would reading
        // `launcherOpen` alone, which still said open then. Opening, it
        // says open only as its source follows, though the launcher's
        // handler moved the row before then, and holds its place before
        // `wanted`; reading the launcher's open alone it would draw the
        // row in the launcher's own turn. And it's worked out twice as
        // the launcher opens, for the row moved and as its source follows,
        // not a third time as the launcher's open reaches it.
        const said = [];
        const asker = besides.createObject(root, { settings: { name: "beside" },
            launcher: openWants });
        asker.drawnChanged.connect(() => said.push(`drawn ${asker.drawn}`));
        asker.wantedChanged.connect(() => said.push(`wanted ${asker.wanted}`));
        asker.directChanged.connect(() => said.push(`direct ${asker.direct}`));
        const shutWorked = asker.worked.times;
        openWants.open = true;
        const opening = asker.worked.times - shutWorked;
        openWants.open = false;
        asker.destroy();
        Expect.expect("a binding needing more than the open says shut as the launcher does",
            said.join(", ") === "direct true, drawn first, wanted true, drawn none, "
                + "direct false, wanted false" && opening === 2,
            `${said.join(", ")}; worked out ${opening} times opening`);
        // The steps held below a source, asked by a binding, are heard
        // inside the source's own turn, opening and shutting: after its
        // following was stamped and before the turn ended, which a function
        // connected after the source's own hears. Asked through heldKeys,
        // which reads the launcher's own open, they were told in the
        // launcher's turn, before the source's began, with no source named.
        // The order among bindings is the same either way, so it shows
        // nothing. And where the launcher's own handler moves the steps as
        // it shuts, the binding says none at once, before its source's turn,
        // and never the steps moved to, as it would reading `launcherOpen`
        // alone, which still said open then. Shut, it reads no step at all:
        // the launcher moving the steps it holds while it's shut, or in its
        // own handler as it opens, works the binding out no further time, as
        // one reading the steps ahead of the open would be.
        const heard = [];
        const stepped = heldBelow.createObject(root, { settings: { name: "below" },
            launcher: openWants });
        const unheldKeys = stepped.keys;
        const keysUnheld = stepped.worked.times;
        openWants.held = [{ row: { from: stepped, key: "own" } },
            { row: { from: stepped, key: "earlier" } }];
        const keysHeldShut = stepped.worked.times - keysUnheld;
        const shutKeys = stepped.keys;
        openWants.enters = [{ row: { from: stepped, key: "own" } },
            { row: { from: stepped, key: "a day" } }];
        stepped.keysChanged.connect(() => heard.push(`keys "${stepped.keys}"`
            + (stepped.launcherTurn.from < 0 ? " before the turn" : "")));
        stepped.launcherOpenChanged.connect(() => heard.push("turned"));
        stepped.launcherTurn.from = -1;
        const keysShut = stepped.worked.times;
        openWants.open = true;
        const keysOpening = stepped.worked.times - keysShut;
        stepped.launcherTurn.from = -1;
        openWants.open = false;
        const keysShutting = stepped.worked.times - keysShut - keysOpening;
        openWants.leaves = [{ row: { from: stepped, key: "own" } },
            { row: { from: stepped, key: "left to" } }];
        stepped.launcherTurn.from = -1;
        openWants.open = true;
        stepped.launcherTurn.from = -1;
        openWants.open = false;
        stepped.destroy();
        openWants.held = [];
        openWants.enters = null;
        openWants.leaves = null;
        Expect.expect("a binding asking the steps held below it hears them in its source's turn",
            unheldKeys === "" && shutKeys === ""
                && heard.join(", ") === 'keys "a day", turned, keys "", turned, '
                + 'keys "a day", turned, keys "" before the turn, turned',
            `shut "${unheldKeys}" then "${shutKeys}" with steps held; ${heard.join(", ")}`);
        Expect.expect("and is worked out once as its source turns, never as the steps move shut",
            keysHeldShut === 0 && keysOpening === 1 && keysShutting === 1,
            `worked out ${keysHeldShut} times as the steps moved shut, ${keysOpening} `
                + `opening, ${keysShutting} shutting`);
        displays.felt("unheard", () => 1);
        theLauncher.open = true;
        const unheard = displays.launcherOpen;
        theLauncher.open = false;
        Expect.expect("a launcher that records no spans is given none, and is followed still",
            theLauncher.spans.length === 0 && unheard && !displays.launcherOpen,
            `${unheard} ${displays.launcherOpen} ${JSON.stringify(theLauncher.spans)}`);
        theLauncher.spansHeard = true;
        openedHeard = [];
        const turning = KeyTimes.now();
        theLauncher.open = true;
        const opened = theLauncher.spans;
        // Its following of the launcher and its own handler's refresh, each a
        // span.
        Expect.expect("opening felt Screens' following it and its own work by its name",
            JSON.stringify(opened.map(span => span.name))
                === '["Screens opening","Screens opening"]',
            JSON.stringify(opened));
        // What binds to a source's `launcherOpen` runs as that turns, so
        // inside the span: heard once, between the two ends of the span
        // noted next after it, which began no sooner than the launcher
        // turned. Ended before what's bound had run, its work would stay
        // in the launcher's own "opening". And that span is the first,
        // before Screens' own handler has run, as a binding on the
        // launcher's open was: a handler finds what's bound to it already
        // turned.
        const bound = openedHeard.length === 1 ? openedHeard[0] : { noted: -1, at: -1 };
        const within = opened[bound.noted] ?? { from: 0, to: -1 };
        Expect.expect("what binds to its launcherOpen runs inside its span",
            openedHeard.length === 1 && bound.open === true && bound.noted === 0
                && turning <= within.from && within.from <= bound.at && bound.at <= within.to,
            `${turning} ${JSON.stringify(openedHeard)} ${JSON.stringify(opened)}`);
        // Stamped inside the work, so a span read after its work, or from 0, fails.
        let inside = -1;
        const before = KeyTimes.now();
        displays.felt("timed", () => {
            inside = KeyTimes.now();
        });
        const timed = theLauncher.spans[theLauncher.spans.length - 1];
        Expect.expect("from before its work to after",
            timed.name === "Screens timed" && before <= timed.from && timed.from <= inside
                && inside <= timed.to,
            `${before} ${inside} ${JSON.stringify(timed)}`);
        const shutFrom = theLauncher.spans.length;
        theLauncher.open = false;
        Expect.expect("shutting is followed in a span of its own, named shutting",
            !displays.launcherOpen && theLauncher.spans.length === shutFrom + 1
                && theLauncher.spans[shutFrom].name === "Screens shutting"
                && openedHeard.length === 2 && openedHeard[1].noted === shutFrom,
            `${JSON.stringify(openedHeard)} ${JSON.stringify(theLauncher.spans)}`);
        // Waiting its turn, its following and then its own handler's work are
        // felt by its name as it's woken, neither in the open's turn.
        displays.followsOpen = false;
        const yetShut = theLauncher.spans.length;
        theLauncher.open = true;
        const inTurn = displays.launcherOpen || theLauncher.spans.length > yetShut;
        displays.followsOpen = true;
        const asWoken = theLauncher.spans.slice(yetShut).map(span => span.name);
        theLauncher.open = false;
        Expect.expect("one waiting its turn is felt following as it's woken, not as it opens",
            !inTurn && JSON.stringify(asWoken) === '["Screens opening","Screens opening"]',
            `following or working in the open's turn ${inTurn}, then ${JSON.stringify(asWoken)}`);
        Expect.expect("work felt while it's shut is shutting, and gives what the work gives",
            displays.feltOpening(() => 7) === 7
                && theLauncher.spans[theLauncher.spans.length - 1].name === "Screens shutting",
            JSON.stringify(theLauncher.spans));
        let thrown = "";
        try {
            displays.felt("throwing", () => {
                throw new Error("thrown");
            });
        } catch (error) {
            thrown = error.message;
        }
        Expect.expect("work that throws still throws, felt all the same",
            thrown === "thrown"
                && theLauncher.spans[theLauncher.spans.length - 1].name === "Screens throwing",
            `${thrown} ${JSON.stringify(theLauncher.spans)}`);
    }
}
