// Drives what For You (modules/quickshell/launcher/Now.qml) tells the journal of the rows
// its head counts, through Quickshell itself: a to-do comes and the shell's first line
// names it under the figure that counts it, then it goes and a line says the figure let
// it go. The lines' words and every case of them are tests/rows-counted.qml's; this holds
// only that Now hands the journal the rows its counts read, as they move. The to-do's
// title is words of his, which the check then looks for in the journal and must not find.
// It exits 0 once both lines were told, and otherwise 1, saying what was.
import qs
import Quickshell
import QtQuick
import "launcher" as Launcher
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The launcher as Now reads it, shut, with no other source.
    QtObject {
        id: theLauncher

        property bool open: false
        property var held: []
        readonly property var sources: []

        function wants(source) {
            return false;
        }
        function resolved(id) {
            return null;
        }
    }

    Launcher.Now {
        id: now

        launcher: theLauncher
        settings: ({ name: "on" })
    }

    // The rows the journal was last told are in Needs You, by name, as words, or ""
    // before its first line.
    function toDoTold() {
        const told = now.headKept.told;
        return typeof told !== "string" ? ""
            : JSON.parse(told).find(figure => figure.says === "in Needs You").names.join(" ");
    }

    // Whether the to-do has come and been told, so its going is what is waited for.
    property bool came: false

    // Each line told moves what Now keeps of the last, so the case waits on that alone.
    Connections {
        target: now

        function onHeadKeptChanged() {
            const told = root.toDoTold();
            if (!root.came && told === "to-do:QEST-1:t3") {
                root.came = true;
                WaitingOnYou.now = [];
            } else if (root.came && told === "" && now.toDoCount === 0) {
                Qt.exit(0);
            }
        }
    }

    // The first line waits on neither the rows' standing still nor a source, so the case
    // waits on the line alone; the to-dos and the looks are never heard whole here, which
    // the line says.
    Component.onCompleted: {
        now.headQuiet = 0;
        now.headBound = 0;
        WaitingOnYou.now = [{ title: "Call the bank", quest: "QEST-1", id: "t3", ready: true }];
    }

    // Only against a hang: both lines are told within a turn or two of the shell's.
    Timer {
        running: true
        interval: 10000
        onTriggered: Expect.fail(`the journal was last told ${JSON.stringify(now.headKept)} `
            + `with ${now.toDoCount} to do, the to-do ${root.came ? "come" : "not yet told"}`)
    }
}
