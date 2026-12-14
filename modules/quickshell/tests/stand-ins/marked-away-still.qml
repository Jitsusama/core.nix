// What the shell keeps of his keys (Still.qml), for the Marked Away
// piece's cases (tests/marked-away.qml): him here by a coming back that
// bears no time, as a shell holds until it has read what the one before
// it kept, which his keys say nothing by, until a case says otherwise.
// A case that says the machine slept (`asleep`) has the
// weighing forget keys in use, once, as the shell's own does over a
// line gone unsaid.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    property var all: ({ state: { word: "here", since: 0, stillFrom: 0 } })
    property bool inUse: false
    property bool locked: false
    property bool asleep: false

    function weigh() {
        if (asleep) {
            asleep = false;
            inUse = false;
        }
    }
}
