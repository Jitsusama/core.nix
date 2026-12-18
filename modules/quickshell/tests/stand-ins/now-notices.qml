// The shell's notices, for the launcher's Now (tests/now-moment.qml): the
// history the case gives, which Now counts and its Desktop holds the
// unread of, their rows served by a stand-in for the notices daemon
// (tests/lib/NoticesDaemon.qml), and no sender with a window.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    property var history: []
    property var live: ({})
    property var resting: ({})
    property var waiting: []
    property bool gathered: false
    // None in front, as Notices.qml's noFront, so Super+N's own rows read.
    property var front: ({ id: null, critical: null, waiting: 0, order: [] })

    // How many times anything asked for a notice to be read, unread or
    // seen, so a case holds that an act asked for none.
    property int marked: 0

    function markRead(ids) {
        marked += 1;
    }
    function seen() {
        marked += 1;
    }
    // How many times Show Them asked for those waiting to be counted as
    // shown (Notices.qml's shown), which reads none and so marks none.
    property int shows: 0
    function shown() {
        shows += 1;
    }
    // Each mark asked, [id, read, how], for a case that reads how one
    // was read.
    property var marks: []
    function mark(id, read, how) {
        marked += 1;
        marks = marks.concat([[id, read, how ?? null]]);
    }

    function senderWindow(app) {
        return null;
    }
}
