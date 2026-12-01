// The timers daemon's held timers, for the launcher's Timers
// (tests/timers.qml): none held until the case gives them, and each act
// noted in asked, by its name and the timer's key (a start by its span and
// name), and answered with what
// the case sets in refusal, or a start with what it sets in started, and
// answering, as the daemon's wire is, until the case says it's gone.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    property var timers: []
    property var stopwatch: null
    property var asked: []
    property var refusal: null
    property var started: null
    property bool answering: true
    signal heard(var keys)
    function timer(key) { return null; }
    function asking(act, key, then) {
        asked = asked.concat([key === "" ? act : `${act} ${key}`]);
        then?.(refusal);
    }
    function start(span, name, then) {
        asked = asked.concat([`start ${span} ${name}`]);
        then?.(started);
    }
    function pause(key, then) { asking("pause", key, then); }
    function resume(key, then) { asking("resume", key, then); }
    function again(key, then) { asking("again", key, then); }
    function add(key, span, then) { asking("add", key, then); }
    function end(key, then) { asking("end", key, then); }
    function run(then) { asking("run", "", then); }
    function stop(then) { asking("stop", "", then); }
    function lap(then) { asking("lap", "", then); }
    function reset(then) { asking("reset", "", then); }
}
