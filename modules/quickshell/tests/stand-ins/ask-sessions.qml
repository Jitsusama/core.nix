// pi's sessions, for the launcher's Ask (tests/ask.qml): each telling of
// a new session is kept as it was asked, with the press its row was run
// with, and a start's row is given the realm the case says to draw, none
// until it says two are linked.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    readonly property string home: Quickshell.env("HOME")
    property var running: []
    property var told: []
    property string drawn: ""

    function tell(words, folder, program, press) {
        told = told.concat([[words, folder, program, press]]);
    }
    function realmDrawn() {
        return drawn;
    }
    function talk(address, words) {
        return true;
    }
    // None of these lives on another machine (Sessions.qml's livesOn).
    function livesOn(address) {
        return "";
    }
}
