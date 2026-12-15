// Home, the house's devices, each with controls made for it rather than
// the network's: first each device by its name, saying what it does now
// (a thermostat its temperature, whether it heats, cools or rests and
// what it's set to; a television whether it's on and what it shows),
// "not answering" first in warning while it's silent, and when it was
// read. Its drawer holds every figure it gives: a thermostat's
// temperature, humidity, each room sensor and whether someone's there,
// and its address. The right arrow lists its controls, a thermostat's
// Mode, Heat To and Cool To, each saying where it stands and stepping
// into its values, its four modes or each half degree three either side
// of where a set point stands, which what's typed finds too, so "heat
// 21" needs no step in; a television's Power, on or in standby, and
// Louder, Quieter, Play and Pause, each pressed by its Return, the
// rest of its remote waiting for a surface of its own. Return on a value
// sets it, drawn at once as it will stand and put back, saying why, if
// the device refuses. A value or a key found from outside says whose it
// is after its name.
//
// net's daemon (modules/net, src/home/rows.rs) makes every row from the
// house it keeps, worded in the launcher's words (words/home.json),
// ordered and served on the ready-row form (ReadyRows.qml), and does each
// value's act through the device's own pairing (src/home/act.rs), so
// nothing here words a row, orders one or reaches a device. The network
// keeps each device's links, addresses and traffic; Home keeps what the
// device does.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "Order.js" as Order

Provider {
    id: provider

    what: "device"

    collection: Words.collection("home")

    // The house's rows as net's daemon serves them, watched while the
    // launcher is open, since the daemon makes them each round whether
    // watched or not.
    ReadyRows {
        id: ready

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/net.sock`
        place: "home"
        make: (row, key) => provider.madeFrom(row, key)
        maker: provider
        drawn: provider.launcherOpen
    }
    // What the daemon serves, for a reader told of each change it hears.
    readonly property alias served: ready

    // A served row as Home draws it. A device is a thing, its drawer
    // served on its row; a control offers its values, so what's typed
    // from the device finds them; a value keeps its control's name as a
    // hidden word, so "heat 21" finds 21.0 °C from outside, and is a
    // choice, with no verbs of its own: its Return asks the daemon its
    // change, the control's row as it will stand drawn meanwhile. A key
    // a television's row presses, its volume's steps or play and pause,
    // is made as a value is, its Return asking the press. A television's
    // app is a thing opened or closed, not a value: found from outside as
    // a value is, its served acts are its verbs, Return the first (Open),
    // and the one on screen holds Close beside it.
    function madeFrom(row, key) {
        if (row.kind === "app")
            return ready.thing(row, key, {
                keywords: Fuzzy.kept(`${row.name ?? ""} ${row.held?.keywords ?? ""}`.trim())
            });
        if (row.kind === "control")
            return ready.thing(row, key,
                { offers: (row.acts ?? []).some(one => one.step === "rows") });
        if (row.kind === "choice" || row.kind === "press")
            return ready.thing(row, key, {
                keywords: Fuzzy.kept(`${row.name ?? ""} ${row.held?.keywords ?? ""}`.trim()),
                fill: row.held?.fill,
                verbs: null,
                targets: undefined
            });
        return ready.thing(row, key, {
            thing: true,
            drawer: () => ready.drawerOf(row, key)
        });
    }

    // Each device, in the daemon's order; its controls and values are a
    // step in, found from outside only by search.
    readonly property var all: ready.rows()
    onAllChanged: changed()

    function everything() {
        return all.slice();
    }

    // What one device's spots are made of, so a change to one makes only
    // its parts again (ReadyRows.stampOf).
    function spotsStampOf(thing) {
        return ready.stampOf(thing);
    }
    property string spotsStamp: JSON.stringify(ready.placings)

    // A device, a control or a value, by its name and the words the
    // daemon serves it with, so "heat 21" finds the Heat To level of 21.0
    // °C and "thermostat" the thermostat; a step in is found at the top.
    function search(typed) {
        const words = Fuzzy.words(typed);
        const need = Fuzzy.letters(words);
        const found = [];
        const matched = prepared => prepared && (prepared.mask & need) === need
            ? Fuzzy.match(prepared, words, false) : { score: -1 };
        for (const key of ready.keys) {
            const row = ready.rowAt(key);
            if (row === null)
                continue;
            const byName = matched(row.prepared);
            const m = byName.score >= 0 ? byName : matched(row.keywords);
            if (m.score >= 0)
                found.push({ score: m.score, grade: m.grade, row: row });
        }
        let finest = 3;
        for (const f of found)
            finest = Math.min(finest, f.grade);
        const kept = Order.sorted(found.filter(f => f.grade === finest),
            (a, b) => b.score - a.score);
        return { rows: kept.map(f => Object.assign({}, f.row, { depth: 0 })), grade: finest };
    }

    // How many devices the house holds, as the launcher counts a
    // collection.
    function counted() {
        return String(all.length);
    }
}
