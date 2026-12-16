// The cells Joel started from Start New Work and left before they stood,
// held for For You until he's been to each (StartsLeft.js says why, and
// what each is), and kept in the shell's state folder so a shell started
// again, as every update starts it, still holds them: a cell started a
// minute before an update is as left after it as before.
//
// The file is read once, as the shell starts, and written whole at each
// change, off the shell's thread, one write at a time (Kept.js), and,
// blocking, as the shell stops with one going or owed.
import Quickshell
import Quickshell.Io
import QtQuick
import "../Kept.js" as Kept
import "StartsLeft.js" as StartsLeft

Scope {
    id: root

    // Those left, the oldest first.
    property var held: []

    // The cell `one` is up and he was told so rather than taken to it.
    // Those whose cells have ended since go as it comes, `addresses` the
    // sessions here, so the file never grows by what nothing lists.
    function left(one, addresses) {
        keep(StartsLeft.left(StartsLeft.standing(held, addresses), one));
    }

    // He's been to the cell at `address`, by whichever road.
    function visited(address) {
        keep(StartsLeft.without(held, address));
    }

    // Those whose cells aren't among `addresses`, the sessions here, have
    // ended, so there's nothing of theirs to go to.
    function standingAmong(addresses) {
        keep(StartsLeft.standing(held, addresses));
    }

    function keep(next) {
        if (next === held)
            return;
        held = next;
        write();
    }

    // Whether a write is going and whether one is owed after it (Kept.js).
    property var keeping: Kept.idle()
    function write() {
        const text = JSON.stringify(held);
        const asked = Kept.asked(keeping, text, file.text());
        keeping = asked.state;
        if (asked.write)
            file.setText(text);
    }
    function written() {
        const ended = Kept.ended(keeping);
        keeping = ended.state;
        if (ended.again)
            Qt.callLater(() => root.write());
    }

    // Said once a shell, since every change would say it again.
    property bool failSaid: false

    FileView {
        id: file
        path: Quickshell.statePath("agents-starts-left.json")
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: root.written()
        onSaveFailed: error => {
            if (!root.failSaid) {
                root.failSaid = true;
                console.warn("launcher: "
                    + Kept.failedSaid("the cells started and left", FileViewError.toString(error)));
            }
            root.written();
        }
    }

    Component.onCompleted: held = StartsLeft.read(file.text())

    // As the shell stops, a write still going or owed is written before it goes.
    Component.onDestruction: {
        if (Kept.owedAtStop(keeping)) {
            file.blockWrites = true;
            file.setText(JSON.stringify(held));
        }
    }
}
