// A QML test's shell over one of the launcher's places, run through
// Quickshell itself: its runtime folder, Expect's `expect`, `same` and
// `fail`, and `launcher`, a stand-in for the launcher as a place asks it.
// The stand-in is open, with nothing typed, matched, held or placed, wants
// every place, runs a frame's work at once, and keeps each refusal and each
// act it was told wasn't done, for the case to read. A case sets what
// differs, as `launcher.open` or `launcher.typed`. A test copies it beside
// itself with Expect.js and holds one as its root, as asked-served.qml,
// asks-served.qml and network-routes.qml in modules/quickshell/tests/ do.
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    readonly property string runtime: Quickshell.env("XDG_RUNTIME_DIR")

    readonly property var expect: Expect.expect
    readonly property var same: Expect.same
    readonly property var fail: Expect.fail

    readonly property StandIn launcher: StandIn {}

    // Its own type rather than a QtObject, so qmllint knows what a case
    // reads and sets of it.
    component StandIn: QtObject {
        property bool open: true
        property string typed: ""
        property var matches: []
        property var held: []
        property var placed: []
        property var answer: null
        // Each refusal, as its row's key and why (Provider.qml's refused).
        property var refusals: []
        // Whether it's walked from outside, as the IPC's do and run walk it
        // (Launcher.qml's cataloguing), and what it said wasn't done then.
        property bool cataloguing: false
        property var toldNots: []

        function wants(source) {
            return true;
        }

        function becomesAll(source, holds, how) {
        }

        function becameNot(key, why) {
            refusals = refusals.concat([`${key} ${why}`]);
        }

        function toldNot(name, act, why) {
            toldNots = toldNots.concat([`${name} ${act} ${why}`]);
        }

        function afterFrame(then) {
            then();
        }

        function enter(row) {
        }
    }
}
