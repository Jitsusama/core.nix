// pi's sessions, for the launcher's Machines (tests/machines-rows.qml):
// a start asked on a machine is kept as it was asked, and a start's row
// is given its realm to draw only once the case says so (`draws`), as
// where two or more are linked.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    readonly property string machine: "anchor"
    readonly property string realm: "personal"
    property var startedOn: null
    property bool draws: false

    function startOn(on, quest, folder, to) {
        startedOn = [on, quest, folder, to];
    }
    function realmDrawn(among) {
        return draws ? among || realm : "";
    }
}
