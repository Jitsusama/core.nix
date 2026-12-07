pragma ComponentBehavior: Bound
// What's typed to talk outlives the shell though words are sent while a
// write still goes (modules/quickshell/Drafts.qml, Kept.js): run twice
// under Quickshell over one state folder. Asked to `put`, a shell sends
// words to two sessions a moment apart, the second's write owed while the
// first's goes, and stops once both are written; asked to `read`, the
// next opens each field with its words. The check fails the first run on
// a write the file let go of unheard. It exits 0 once every case holds,
// and otherwise 1, saying which didn't.
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "Kept.js" as Kept

ShellRoot {
    id: root

    // What the check asks of this run, as KEPT: put or read.
    readonly property string asked: Quickshell.env("KEPT")

    Drafts {
        id: drafts
    }

    function sending() {
        drafts.sent("KEPT01", "first words");
        drafts.sent("KEPT02", "second words");
        Expect.same("words sent while a write goes are owed one after it", drafts.keeping,
            { writing: true, owed: true });
        written.start();
    }

    function opening() {
        Expect.same("a shell opens each field with the words the last one sent",
            [drafts.kept("KEPT01").text, drafts.kept("KEPT02").text],
            ["first words", "second words"]);
        // Once the shell runs: asked before, a shell being made doesn't stop.
        Qt.callLater(Qt.exit, 0);
    }

    // Stops once no write is going or owed, however long the disk takes;
    // the check's own limit ends a shell that never writes.
    Timer {
        id: written

        interval: 20
        repeat: true
        onTriggered: {
            if (Kept.owedAtStop(drafts.keeping))
                return;
            stop();
            Qt.exit(0);
        }
    }

    function begin() {
        try {
            if (asked === "put")
                sending();
            else
                opening();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }

    // Once every part is made: the fields' words are read as Drafts
    // itself completes, which may be after this does.
    Component.onCompleted: Qt.callLater(root.begin)
}
