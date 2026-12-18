pragma ComponentBehavior: Bound
// Asks Sessions (modules/quickshell/Sessions.qml) whether the machine has
// room for the next session of a reopening, and whether the next may be
// told to carry on, as the machine queue's verdict changes under it, with
// niri stood in (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml)
// and no queue running: this writes the verdict itself, whole, and asks at
// once. Each ask is answered by what the file says as it's asked. A view
// that waited for its first load alone answered each from the ask before,
// since a reload reads in the background: a queue with room again held the
// next session until the look after, and one over again let it begin.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    readonly property string folder: `${Quickshell.env("XDG_RUNTIME_DIR")}/jobs`
    readonly property var room: ({ over: [], pressure: { io: 0 } })
    readonly property var full: ({ over: ["memory"], pressure: { io: 0 } })

    // The queue says `machine` now, its heartbeat this moment's.
    function says(machine: var): void {
        queue.setText(JSON.stringify({ heartbeat: Date.now() / 1000, machine: machine }));
    }
    // A machine with room whose uplink sends `mbit`.
    function sending(mbit: real): var {
        return Object.assign({ uplink: { sentMbit: mbit } }, root.room);
    }
    // A session a reopening opened, as it asks whether to tell it.
    readonly property var opened: ({ id: "s-opened" })

    function cases(): void {
        Expect.expect("with no queue written, nothing holds the next session back",
            Sessions.hasRoom(), queue.text());
        root.says(root.full);
        Expect.expect("a queue saying the memory is over holds the next session",
            !Sessions.hasRoom(), queue.text());
        root.says(root.room);
        Expect.expect("a queue with room again is heard at the next ask, not the one after",
            Sessions.hasRoom(), queue.text());
        root.says(root.full);
        Expect.expect("and one over again is heard at the next", !Sessions.hasRoom(),
            queue.text());
        root.says(root.sending(6));
        Expect.expect("a busy uplink keeps the next session from being told to carry on",
            !Sessions.carryOnNow(root.opened, null), queue.text());
        root.says(root.sending(1));
        Expect.expect("and a quiet one lets it be told at the next ask",
            Sessions.carryOnNow(root.opened, null), queue.text());
    }

    // What this writes is on the disk before the turn is over, and what it
    // says of a failed case is read the same way.
    FileView {
        id: queue
        path: `${root.folder}/queue.json`
        blockAllReads: true
        blockWrites: true
        printErrors: false
    }

    // The queue's folder, which its daemon makes: made here before
    // Sessions is, so the view it reads the verdict by finds it.
    Process {
        command: ["mkdir", root.folder]
        running: true
        onExited: code => {
            if (code !== 0)
                return Expect.fail(`couldn't make ${root.folder}: mkdir ended ${code}`);
            // Sessions is made as it's first named, and its view begins
            // its own first read then.
            if (Sessions.roomPace > 0)
                settled.start();
        }
    }

    // That first read lands before the first case asks, in a second on
    // the slowest builder: an ask that met it under way would be answered
    // by it, and would leave another under way for the ask after
    // (modules/quickshell/fileview-reads-again.patch). Past it nothing is
    // timed: each ask waits for its own read, so the cases run in one turn.
    Timer {
        id: settled
        interval: 1000
        onTriggered: Expect.run(root.cases)
    }
}
