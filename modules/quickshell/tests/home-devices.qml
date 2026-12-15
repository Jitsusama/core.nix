pragma ComponentBehavior: Bound
// Drives the launcher's Home (modules/quickshell/launcher/Home.qml)
// through Quickshell itself, over a stand-in for net's daemon serving the
// house's rows ready, as modules/net's src/home/rows.rs makes them: a
// thermostat with its Mode and its Heat To inside it, Mode's values and
// two of Heat To's levels inside those, a second thermostat with its Mode,
// and a television not answering with its Louder inside it. Each row is
// its own thing, as net serves it, so the two thermostats and their Modes
// are rows apart.
// Home watches the place home on net's socket, lists each device in the
// daemon's order saying what it does, each under a key of its own,
// steps from the thermostat into its controls and from Mode into its
// values, and finds a value by its control's name. Then a value's act is run as its Return runs it, though
// no Return is pressed, since Launcher.qml isn't here: first refused, its
// Mode drawn as it would stand and put back with the daemon's words; then
// done, its Mode drawn at once, before the daemon tells the change, and
// then as told, each time under its own Mode's key alone, the second
// thermostat's left as it stood. Last, the television's Louder, found by "volume up" and
// saying whose it is, asks its key pressed: refused first, saying the
// set's words, then done. Then the daemon tells the television answering
// with Netflix on its screen, its Apps row holding Netflix and YouTube:
// Netflix, chosen, holds Open and Close, its Return asking it opened and
// its second act closed; YouTube holds Open alone. It exits 0 once every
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

    // The launcher as Home reads it: open, nothing typed, and each row an
    // act draws as it becomes, and each it takes back, kept by its key.
    QtObject {
        id: theLauncher

        property bool open: true
        property string typed: ""
        property var answer: null
        property var held: []
        property var matches: []
        property var placed: []
        readonly property var sources: []
        property var becoming: ({})
        property var takenBack: null

        // No frame is drawn here, so what waits on one runs at once.
        function afterFrame(then) {
            then();
        }
        function becomesAll(provider, holds, how) {
            const now = Object.assign({}, becoming);
            for (const one of holds)
                now[one.key] = one.row;
            becoming = now;
        }
        function becameNot(key, why) {
            takenBack = { key: key, why: why };
        }
    }

    readonly property string device: "mac:02:00:00:00:00:0d"
    readonly property string second: "mac:02:00:00:00:00:0e"
    readonly property string thermostat: root.rowOf(device)
    readonly property string mode: `${thermostat}:mode`
    // The key the launcher holds the first thermostat's Mode by: its thing.
    readonly property string modeThing: `home:${device}:mode`
    readonly property string refusal: "thermostat 1 refused the change"
    readonly property string unpressed: "Living Room didn't answer the key"

    // A row as net's daemon serves it, in the ready-rows crate's wrap.
    function served(key, fields) {
        return { key: key, kind: "row", row: Object.assign({ key: key, place: "home",
                hue: "machine", depth: 0, side: [], acts: [] }, fields) };
    }

    // The key net serves a device's row under.
    function rowOf(at) {
        return `row:home:${at}`;
    }

    // The thermostat `at` in the mode `standing`, heating to 22.0 °C.
    function thermostatRow(standing, at, name, order) {
        return served(rowOf(at), {
            thing: `home:${at}`,
            kind: "thermostat",
            order: order,
            name: name,
            glyph: "thermostat",
            side: [{ said: "21.9 \u00b0C" }, { said: "heating" },
                { said: standing === "cool" ? "set to 25.0 \u00b0C" : "set to 22.0 \u00b0C" }],
            drawer: { title: name,
                facts: [{ name: "Humidity", said: "47% humidity" }] },
            held: { device: at },
            acts: [{ key: "verb:more", step: "rows" }, { key: "verb:details", step: "drawer" }]
        });
    }
    // The control `name` of the thermostat `at`, named `label`, saying `said`.
    function control(at, name, label, order, said) {
        return served(`${rowOf(at)}:${name}`, {
            thing: `home:${at}:${name}`,
            kind: "control",
            order: order,
            name: label,
            parent: rowOf(at),
            depth: 1,
            side: [{ said: said }],
            acts: [{ key: "verb:more", step: "rows" }]
        });
    }
    function modeRow(standing, at = device, order = 2048) {
        return control(at, "mode", "Mode", order, standing === "cool" ? "Cool" : "Heat");
    }
    // A value of the thermostat `at`'s control `name`, its act setting it to `to`.
    function value(at, name, to, order, said, chosen, becomes) {
        const parent = `${rowOf(at)}:${name}`;
        return served(`${parent}:${to}`, {
            thing: `verb:home-set:${at}:${name}:${to}`,
            kind: "choice",
            order: order,
            name: said,
            hue: "action",
            parent: parent,
            depth: 2,
            side: chosen ? [{ said: "chosen" }] : [],
            held: { keywords: `${name} ${to}`, fill: { control: name, value: to } },
            acts: [{ key: "verb:home-set", ask: { ask: "home", do: "set",
                        device: at, control: name, to: to },
                    becomes: becomes }]
        });
    }
    readonly property string tv: "row:home:mac:02:00:00:00:00:90"
    readonly property var television: served(tv, {
            thing: "home:mac:02:00:00:00:00:90",
            kind: "television",
            order: 8192,
            name: "Living Room",
            glyph: "television",
            side: [{ said: "not answering", hue: "warning" }, { said: "on" }],
            acts: [{ key: "verb:more", step: "rows" }, { key: "verb:details", step: "drawer" }]
        })
    readonly property var louder: served(`${tv}:volume-up`, {
            thing: "verb:home-louder:mac:02:00:00:00:00:90",
            kind: "press",
            order: 9216,
            name: "Louder",
            hue: "action",
            parent: tv,
            depth: 1,
            note: [{ said: "Living Room" }],
            held: { keywords: "volume volume up" },
            acts: [{ key: "verb:home-louder", ask: { ask: "home", do: "press",
                        device: "mac:02:00:00:00:00:90", key: "volume-up" } }]
        })
    // The television answering with Netflix on its screen, its Apps row
    // saying so, and an app's row for each it has, Return opening it and
    // the one on screen closing as its second act.
    readonly property string apps: `${tv}:apps`
    function app(id, name, order, onScreen) {
        const asked = (verb, act) => ({ key: verb, ask: { ask: "home", do: act,
                    device: "mac:02:00:00:00:00:90", app: id } });
        return served(`${apps}:${id}`, {
            thing: `verb:home-open:mac:02:00:00:00:00:90:${id}`,
            kind: "app",
            order: order,
            name: name,
            hue: "action",
            parent: apps,
            depth: 2,
            side: onScreen ? [{ said: "chosen" }] : [],
            note: [{ said: "Living Room" }],
            held: { keywords: `apps ${name} Living Room` },
            acts: [asked("verb:home-open", "open")]
                .concat(onScreen ? [asked("verb:home-close", "close")] : [])
        });
    }
    function showing() {
        return [served(tv, {
                thing: "home:mac:02:00:00:00:00:90",
                kind: "television",
                order: 8192,
                name: "Living Room",
                glyph: "television",
                side: [{ said: "on" }, { said: "showing Netflix" }],
                acts: [{ key: "verb:more", step: "rows" }, { key: "verb:details", step: "drawer" }]
            }), served(apps, {
                thing: "home:mac:02:00:00:00:00:90:apps",
                kind: "control",
                order: 8448,
                name: "Apps",
                parent: tv,
                depth: 1,
                side: [{ said: "Netflix" }],
                acts: [{ key: "verb:more", step: "rows" }]
            }), app("3201907018807", "Netflix", 8576, true),
            app("111299001912", "YouTube", 8704, false)];
    }
    // The first thermostat in the mode `standing`, its Mode, its Heat To and their values.
    function house(standing) {
        const heatAt = said => control(device, "heat", "Heat To", 4096, said);
        const set = (name, to, order, said, chosen, becomes) =>
            value(device, name, to, order, said, chosen, becomes.row);
        return [thermostatRow(standing, device, "thermostat 1", 1024), modeRow(standing),
            set("mode", "heat", 3072, "Heat", standing === "heat", modeRow("heat")),
            set("mode", "cool", 3584, "Cool", standing === "cool", modeRow("cool")),
            heatAt("22.0 \u00b0C"),
            set("heat", "21.0", 5120, "21.0 \u00b0C", false, heatAt("21.0 \u00b0C")),
            set("heat", "22.0", 5632, "22.0 \u00b0C", true, heatAt("22.0 \u00b0C"))];
    }
    // The second thermostat, heating, its Mode and Mode's values alone.
    function secondHouse() {
        const modeAt = standing => modeRow(standing, second, 6400);
        return [thermostatRow("heat", second, "thermostat 2", 6144), modeAt("heat"),
            value(second, "mode", "heat", 6656, "Heat", true, modeAt("heat").row),
            value(second, "mode", "cool", 6912, "Cool", false, modeAt("cool").row)];
    }

    // The shell's watch, what it watched, the changes it asked, whether
    // the next is refused, and the mode a done change is held to tell.
    property var watch: null
    property var watched: null
    property var asked: []
    property bool refuseNext: false
    property string toTell: ""

    // A stand-in for net's daemon: hello, a watch of the place home
    // answered whole, and a change refused in the daemon's words, or done
    // and told a step later, as the daemon's next round tells it.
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
                            records: root.house("heat").concat(root.secondHouse(),
                                [root.television, root.louder]) };
                    } else if (ask.ask === "home" && root.refuseNext) {
                        root.asked = root.asked.concat([ask]);
                        root.refuseNext = false;
                        const said = ask.do === "press" ? root.unpressed : root.refusal;
                        answer = { id: ask.id, error: { code: "refused",
                                message: said, said: said } };
                    } else if (ask.ask === "home") {
                        root.asked = root.asked.concat([ask]);
                        root.toTell = ask.to ?? "";
                        answer = { id: ask.id, done: true };
                    } else {
                        answer = { id: ask.id, ok: true };
                    }
                    socket.write(`${JSON.stringify(answer)}\n`);
                    socket.flush();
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
                else if (root.waiting === "the refusal taken back")
                    root.takenBack();
                else if (root.waiting === "the change drawn")
                    root.drawn();
                else if (root.waiting === "the change told")
                    root.changed();
                else if (root.waiting === "the press refused")
                    root.pressRefused();
                else if (root.waiting === "the key pressed")
                    root.pressed();
                else if (root.waiting === "the apps told")
                    root.appsTold();
                else if (root.waiting === "the app opened")
                    root.opened();
                else if (root.waiting === "the app closed")
                    root.closed();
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

    // The rows of the thermostat's controls, each by its name and side.
    function sides(rows) {
        return rows.map(row => `${row.name} ${row.side}`).join(", ");
    }
    // Mode's Cool, as the thermostat's rows stand now.
    function cool() {
        return home.everything()[0].verbs()[0].verbs()[1];
    }
    // Each row an act drew, by its name and side.
    function drawnRows() {
        return Object.values(theLauncher.becoming).map(row => `${row?.name} ${row?.side}`);
    }
    // Whether a row an act drew reads Mode at `said`.
    function drawnAt(said) {
        return drawnRows().includes(`Mode ${said}`);
    }

    // Each device in the daemon's order, saying what it does; the
    // thermostat holding its controls a step in, Mode its values; values
    // found by their control's name; then Cool's act, which is refused.
    function listed() {
        const devices = home.everything();
        if (devices.length < 3)
            return;
        root.waiting = "the refusal taken back";
        Expect.expect("the place home watched on net's socket", root.watched.place === "home"
            && [].concat(root.watched.kind).includes("row"), JSON.stringify(root.watched));
        Expect.expect("each device, in the daemon's order", devices.map(row => row.name)
            .join(", ") === "thermostat 1, thermostat 2, Living Room",
            devices.map(row => row.name));
        const keys = devices.map(row => row.key);
        Expect.expect("two thermostats are two rows, each under a key of its own",
            new Set(keys).size === 3 && keys[0] === `home:${device}`, JSON.stringify(keys));
        const modes = [devices[0], devices[1]].map(row => row.verbs()[0]?.key);
        Expect.expect("each thermostat's Mode is a row of its own",
            JSON.stringify(modes) === JSON.stringify([root.modeThing, `home:${second}:mode`]),
            JSON.stringify(modes));
        Expect.expect("the thermostat says what it does and what it's set to",
            devices[0].side === "21.9 \u00b0C \u00b7 heating \u00b7 set to 22.0 \u00b0C",
            devices[0].side);
        Expect.expect("a television not answering says so first",
            devices[2].side === "not answering \u00b7 on", devices[2].side);
        // Served as a ready row's fact is, a name and what it said, so the
        // launcher's reader draws it rather than a blank label and value.
        const facts = devices[0].drawer()?.facts ?? [];
        Expect.expect("the thermostat's drawer draws the figure net serves, named",
            facts.map(fact => `${fact.label}: ${fact.value}`).join(", ")
                === "Humidity: 47% humidity", JSON.stringify(facts));
        const controls = devices[0].verbs();
        Expect.expect("the thermostat holds its controls a step in, saying where each stands",
            sides(controls) === "Mode Heat, Heat To 22.0 \u00b0C", sides(controls));
        Expect.expect("Mode holds its values, the chosen one saying so",
            sides(controls[0].verbs()) === "Heat chosen, Cool ", sides(controls[0].verbs()));
        const found = home.search("mode cool").rows;
        Expect.expect("\"mode cool\" finds each thermostat's Cool, each its own",
            found.map(row => row.name).join() === "Cool,Cool"
                && found[0].key !== found[1].key, found.map(row => `${row.name} ${row.key}`));
        const level = home.search("heat 21").rows;
        Expect.expect("\"heat 21\" finds Heat To's 21.0 \u00b0C with no step in",
            level[0]?.name === "21.0 \u00b0C", level.map(row => row.name));
        root.refuseNext = true;
        root.cool().run();
    }

    // The daemon refused Cool's change: its Mode was drawn at Cool while
    // asked, then taken back with the daemon's words, and stands at Heat.
    function takenBack() {
        if (theLauncher.takenBack === null)
            return;
        root.waiting = "the change drawn";
        Expect.expect("Cool's act drew its Mode at Cool while it was asked", root.drawnAt("Cool"),
            root.drawnRows());
        Expect.expect("Cool's act drew the first thermostat's Mode alone, and took back that",
            JSON.stringify(Object.keys(theLauncher.becoming)) === JSON.stringify([root.modeThing])
                && theLauncher.takenBack.key === root.modeThing,
            `${JSON.stringify(Object.keys(theLauncher.becoming))} ${theLauncher.takenBack.key}`);
        Expect.expect("the refusal was handed on in the daemon's words",
            String(theLauncher.takenBack.why).includes("refused the change"),
            theLauncher.takenBack.why);
        Expect.expect("the refused Mode still stands at Heat",
            home.everything()[0].verbs()[0]?.side === "Heat",
            home.everything()[0].verbs()[0]?.side);
        theLauncher.becoming = {};
        root.cool().run();
    }

    // The daemon did Cool's change and hasn't told it yet: its Mode is
    // drawn at Cool all the same, as the act's own row says it becomes.
    // Then the daemon tells the thermostat cooling to 25.0 °C.
    function drawn() {
        if (root.toTell === "")
            return;
        root.waiting = "the change told";
        Expect.expect("Cool's act drew its Mode at Cool before the daemon told it",
            root.drawnAt("Cool"), root.drawnRows());
        Expect.expect("the house wasn't told before its Mode was drawn",
            home.everything()[0].verbs()[0]?.side === "Heat",
            home.everything()[0].verbs()[0]?.side);
        Watch.tell(root.watch, { changed: root.house(root.toTell) });
    }

    // The daemon told the thermostat cooling to 25.0 °C: its row and its
    // Mode say so, after the two asks, the refused and the done. Then the
    // television's Louder, a step in and found from outside, is run.
    function changed() {
        const devices = home.everything();
        if (!devices[0]?.side.includes("25.0"))
            return;
        Expect.expect("Cool's act asked net's daemon to set the mode to cool, twice",
            JSON.stringify(root.asked.map(ask => [ask.do, ask.device, ask.control, ask.to]))
            === JSON.stringify([["set", device, "mode", "cool"], ["set", device, "mode", "cool"]]),
            JSON.stringify(root.asked));
        Expect.expect("the thermostat's Mode now stands at Cool",
            devices[0].verbs()[0]?.side === "Cool", devices[0].verbs()[0]?.side);
        Expect.expect("the second thermostat's Mode still stands at Heat",
            devices[1].verbs()[0]?.side === "Heat", devices[1].verbs()[0]?.side);
        root.waiting = "the press refused";
        const keys = devices[2].verbs();
        Expect.expect("the television holds Louder a step in",
            keys.map(row => row.name).join() === "Louder", keys.map(row => row.name));
        const found = home.search("volume up").rows;
        Expect.expect("\"volume up\" finds Louder, saying whose it is",
            found[0]?.name === "Louder" && found[0]?.note === "Living Room",
            found.map(row => `${row.name} ${row.note}`));
        theLauncher.takenBack = null;
        root.refuseNext = true;
        keys[0].run();
    }

    // The daemon refused Louder's press: the set's words are handed on,
    // so a press that does nothing never passes as done. Then it's run again.
    function pressRefused() {
        if (theLauncher.takenBack === null)
            return;
        root.waiting = "the key pressed";
        Expect.expect("the refused press was handed on in the set's words",
            String(theLauncher.takenBack.why).includes("didn't answer the key"),
            theLauncher.takenBack.why);
        home.everything()[2].verbs()[0].run();
    }

    // Louder's act asked net's daemon to press the television's key.
    function pressed() {
        if (root.asked.length < 4)
            return;
        root.waiting = "the apps told";
        const last = root.asked[3];
        Expect.expect("Louder asked the television's volume-up pressed",
            JSON.stringify([last.do, last.device, last.key])
            === '["press","mac:02:00:00:00:00:90","volume-up"]', JSON.stringify(last));
        Watch.tell(root.watch, { changed: root.showing() });
    }

    // The television's apps, a step into its Apps row.
    function appsOf() {
        return home.everything()[2].verbs().find(row => row.name === "Apps")?.verbs() ?? [];
    }
    // What `ask`, an app's, asked: its act, device and app.
    function appAsked(ask) {
        return JSON.stringify([ask?.do, ask?.device, ask?.app]);
    }

    // The television answers with Netflix on its screen: its Apps row says
    // so, Netflix is chosen and holds Open and Close, YouTube Open alone,
    // and an app is found from outside by its name. Then Netflix's Return.
    function appsTold() {
        if (!home.everything()[2]?.side.includes("showing"))
            return;
        root.waiting = "the app opened";
        const inside = home.everything()[2].verbs();
        const appsRow = inside.find(row => row.name === "Apps");
        Expect.expect("the Apps row says the app on screen", appsRow?.side === "Netflix",
            sides(inside));
        const listed = root.appsOf();
        Expect.expect("the Apps row holds each app, the one on screen chosen",
            sides(listed) === "Netflix chosen, YouTube ", sides(listed));
        const named = row => row.verbs().map(one => one.name).join(", ");
        Expect.expect("the app on screen holds Open, then Close",
            named(listed[0]) === "Open, Close", named(listed[0]));
        Expect.expect("an app off the screen holds Open alone, no Close to reach",
            named(listed[1]) === "Open", named(listed[1]));
        const found = home.search("apps youtube").rows;
        Expect.expect("\"apps youtube\" finds YouTube from outside",
            found[0]?.name === "YouTube", found.map(row => row.name));
        listed[0].run();
    }

    // Netflix's Return asked it opened; then its second act is run.
    function opened() {
        if (root.asked.length < 5)
            return;
        root.waiting = "the app closed";
        Expect.expect("Netflix's Return asked it opened", root.appAsked(root.asked[4])
            === '["open","mac:02:00:00:00:00:90","3201907018807"]',
            JSON.stringify(root.asked[4]));
        root.appsOf()[0].verbs()[1].run();
    }

    // Netflix's second act asked it closed.
    function closed() {
        if (root.asked.length < 6)
            return;
        root.waiting = "the end";
        Expect.expect("Netflix's Close asked it closed", root.appAsked(root.asked[5])
            === '["close","mac:02:00:00:00:00:90","3201907018807"]',
            JSON.stringify(root.asked[5]));
        Qt.callLater(() => Qt.exit(0));
    }
}
