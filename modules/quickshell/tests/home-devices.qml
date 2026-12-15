pragma ComponentBehavior: Bound
// Drives the launcher's Home (modules/quickshell/launcher/Home.qml)
// through Quickshell itself, over a stand-in for net's daemon serving the
// house's rows ready, as modules/net's src/home/rows.rs makes them: a
// thermostat with its Mode inside it and Mode's values inside that, and a
// television. Home watches the place home on net's socket, lists each
// device in the daemon's order saying what it does, steps from the
// thermostat into its Mode and from Mode into its values, finds a value
// by its control's name, and asks the daemon the change a value's Return
// serves, then draws the change the daemon tells. It exits 0 once every
// case holds, and otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "Watch.js" as Watch
import "launcher" as Launcher

ShellRoot {
    id: root

    property string waiting: "the house served"

    // The launcher as Home reads it: open, nothing typed.
    QtObject {
        id: theLauncher

        property bool open: true
        property string typed: ""
        property var answer: null
        property var held: []
        property var matches: []
        property var placed: []
        readonly property var sources: []

        // No frame is drawn here, so what waits on one runs at once.
        function afterFrame(then) {
            then();
        }
    }

    readonly property string thermostat: "row:home:mac:02:00:00:00:00:0d"
    readonly property string mode: `${thermostat}:mode`

    // A row as net's daemon serves it, in the ready-rows crate's wrap.
    function served(key, fields) {
        return { key: key, kind: "row", row: Object.assign({ key: key, place: "home",
                hue: "machine", depth: 0, side: [], acts: [] }, fields) };
    }

    // The thermostat set to `standing`, heating to 22.0 °C.
    function device(standing) {
        return served(thermostat, {
            thing: "home:thermostat",
            kind: "thermostat",
            order: 1024,
            name: "thermostat 1",
            glyph: "thermostat",
            side: [{ said: "21.9 \u00b0C" }, { said: "heating" },
                { said: standing === "cool" ? "set to 25.0 \u00b0C" : "set to 22.0 \u00b0C" }],
            drawer: { title: "thermostat 1",
                facts: [{ label: "Humidity", value: "47% humidity" }] },
            held: { device: "mac:02:00:00:00:00:0d" },
            acts: [{ key: "verb:more", step: "rows" }, { key: "verb:details", step: "drawer" }]
        });
    }
    function control(standing) {
        return served(mode, {
            thing: "home:mode",
            kind: "control",
            order: 2048,
            name: "Mode",
            parent: thermostat,
            depth: 1,
            side: [{ said: standing === "cool" ? "Cool" : "Heat" }],
            acts: [{ key: "verb:more", step: "rows" }]
        });
    }
    function value(to, order, standing) {
        return served(`${mode}:${to}`, {
            thing: `home:mode:${to}`,
            kind: "choice",
            order: order,
            name: to === "cool" ? "Cool" : "Heat",
            hue: "action",
            parent: mode,
            depth: 2,
            side: standing === to ? [{ said: "chosen" }] : [],
            held: { keywords: `mode ${to}`, fill: { control: "mode", value: to } },
            acts: [{ key: "verb:home-set", ask: { ask: "home", do: "set",
                        device: "mac:02:00:00:00:00:0d", control: "mode", to: to },
                    becomes: control(to).row }]
        });
    }
    readonly property var television: served("row:home:mac:02:00:00:00:00:90", {
            thing: "home:television",
            kind: "television",
            order: 4096,
            name: "Living Room",
            glyph: "television",
            side: [{ said: "on" }],
            acts: [{ key: "verb:details", step: "drawer" }]
        })
    function house(standing) {
        return [device(standing), control(standing), value("heat", 3072, standing),
            value("cool", 3584, standing)];
    }

    // The shell's watch, what it watched, and the changes it asked.
    property var watch: null
    property var watched: null
    property var asked: []

    // A stand-in for net's daemon: hello, a watch of the place home
    // answered whole, and a change done, then told as the thermostat now
    // stands, as the daemon's next round tells it.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/net.sock`
        handler: Socket {
            id: socket

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "net", state: "running" };
                    } else if (ask.ask === "watch") {
                        root.watch = { socket: socket, id: ask.id };
                        root.watched = ask;
                        answer = { id: ask.id,
                            records: root.house("heat").concat([root.television]) };
                    } else if (ask.ask === "home") {
                        root.asked = root.asked.concat([ask]);
                        answer = { id: ask.id, done: true };
                    } else {
                        answer = { id: ask.id, ok: true };
                    }
                    socket.write(`${JSON.stringify(answer)}\n`);
                    socket.flush();
                    if (ask.ask === "home")
                        Watch.tell(root.watch, { changed: root.house(ask.to) });
                }
            }
        }
    }

    Launcher.Home {
        id: home

        launcher: theLauncher
        settings: ({ name: "Home" })
    }

    // Each case waits for what it needs, looked for as the turns go by.
    Timer {
        running: true
        repeat: true
        interval: 50
        onTriggered: {
            try {
                if (root.waiting === "the house served")
                    root.listed();
                else if (root.waiting === "the change told")
                    root.changed();
            } catch (error) {
                root.waiting = "a failure";
                Expect.fail(error.message);
            }
        }
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: Expect.fail(`never came: ${root.waiting}`)
    }

    // Each device in the daemon's order, saying what it does; the
    // thermostat holding Mode a step in, Mode its values; a value found
    // by its control's name; then Cool's Return asks its change.
    function listed() {
        const devices = home.everything();
        if (devices.length < 2)
            return;
        root.waiting = "the change told";
        Expect.expect("the place home watched on net's socket", root.watched.place === "home"
            && [].concat(root.watched.kind).includes("row"), JSON.stringify(root.watched));
        Expect.expect("each device, in the daemon's order", devices.map(row => row.name)
            .join(", ") === "thermostat 1, Living Room", devices.map(row => row.name));
        Expect.expect("the thermostat says what it does and what it's set to",
            devices[0].side === "21.9 \u00b0C \u00b7 heating \u00b7 set to 22.0 \u00b0C",
            devices[0].side);
        const controls = devices[0].verbs();
        Expect.expect("the thermostat holds its Mode a step in, saying where it stands",
            controls.map(row => `${row.name} ${row.side}`).join() === "Mode Heat",
            controls.map(row => `${row.name} ${row.side}`));
        const values = controls[0].verbs();
        Expect.expect("Mode holds its values, the chosen one saying so",
            values.map(row => `${row.name} ${row.side}`).join(", ") === "Heat chosen, Cool ",
            values.map(row => `${row.name} ${row.side}`));
        const found = home.search("mode cool").rows;
        Expect.expect("\"mode cool\" finds Cool", found[0]?.name === "Cool",
            found.map(row => row.name));
        values[1].run();
    }

    // The daemon asked Cool's change and told the thermostat cooling to
    // 25.0 °C: its row and its Mode say so.
    function changed() {
        const devices = home.everything();
        if (!devices[0]?.side.includes("25.0"))
            return;
        root.waiting = "the end";
        Expect.expect("Cool's Return asked net's daemon to set the mode to cool",
            JSON.stringify(root.asked.map(ask => [ask.do, ask.device, ask.control, ask.to]))
            === '[["set","mac:02:00:00:00:00:0d","mode","cool"]]', JSON.stringify(root.asked));
        Expect.expect("the thermostat's Mode now stands at Cool",
            devices[0].verbs()[0]?.side === "Cool", devices[0].verbs()[0]?.side);
        Qt.callLater(() => Qt.exit(0));
    }
}
