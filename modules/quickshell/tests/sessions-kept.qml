pragma ComponentBehavior: Bound
// What Sessions keeps of the asks the owner put off outlives the shell
// (modules/quickshell/Sessions.qml, Kept.js): run twice under Quickshell
// over one state folder, with no daemon listening. Asked to `put`, a shell
// puts two asks off a moment apart, the second waiting on the first's
// write, and stops once both are written; asked to `read`, the next starts
// with both, as the file holds them, read before anything asks. Each
// first holds Kept.js to how a record is written: one write at a time, one
// asked for meanwhile owed and following it, nothing written that the file
// already holds, and a failed write said. It exits 0 once every case
// holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "Kept.js" as Kept

ShellRoot {
    id: root

    // What the check asks of this run, as KEPT: put or read.
    readonly property string asked: Quickshell.env("KEPT")
    // The two asks put off, each by its session's address, as the file
    // holds them.
    readonly property var both: ({
        KEPT01: "KEPT01 question first",
        KEPT02: "KEPT02 approval second"
    })

    function expect(what, got, want) {
        if (JSON.stringify(got) !== JSON.stringify(want))
            throw new Error(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
    }

    function keepingHolds() {
        const idle = Kept.idle();
        const going = { writing: true, owed: false };
        const owing = { writing: true, owed: true };
        const first = Kept.asked(idle, "a", "");
        expect("a record changed is written at once", first, { state: going, write: true });
        const second = Kept.asked(first.state, "b", "a");
        expect("one asked for while a write goes is owed", second, { state: owing, write: false });
        expect("and a third is owed the same", Kept.asked(second.state, "c", "a"), second);
        const owed = { writing: false, owed: true };
        expect("a write ended with one owed asks again, still owing it", Kept.ended(owing),
            { state: owed, again: true });
        expect("and with none owed asks nothing", Kept.ended(going),
            { state: idle, again: false });
        expect("the one owed is written when asked for", Kept.asked(owed, "b", "a"),
            { state: going, write: true });
        expect("what the file holds already isn't written, nor owed",
            [idle, owed].map(state => Kept.asked(state, "a", "a")),
            [{ state: idle, write: false }, { state: idle, write: false }]);
        expect("a shell stopping writes what's going or owed",
            [idle, going, owing, owed].map(Kept.owedAtStop), [false, true, true, true]);
        expect("a failed write says what won't outlast the shell",
            Kept.failedSaid("the asks put off", "no room"),
            "couldn't keep the asks put off, so they won't outlast this shell: no room");
    }

    function put() {
        Sessions.putOffWant("kept01", both.KEPT01);
        Sessions.putOffWant("kept02", both.KEPT02);
        expect("the second ask put off waits on the first's write", Sessions.wantsKeeping,
            { writing: true, owed: true });
        written.start();
    }

    function read() {
        expect("a shell starts with the asks the last one put off",
            [Sessions.wantsLeft.KEPT01?.known, Sessions.wantsLeft.KEPT02?.known],
            [both.KEPT01, both.KEPT02]);
        // Once the shell runs: asked before, a shell being made doesn't stop.
        Qt.callLater(() => Qt.exit(0));
    }

    // Stops once neither write is going or owed, however long the disk
    // takes; the check's own limit ends a shell that never writes.
    Timer {
        id: written

        interval: 20
        repeat: true
        onTriggered: {
            if (Kept.owedAtStop(Sessions.wantsKeeping))
                return;
            stop();
            Qt.exit(0);
        }
    }

    Component.onCompleted: {
        try {
            keepingHolds();
            if (asked === "put")
                put();
            else
                read();
        } catch (error) {
            console.warn(`FAIL ${error.message}`);
            Qt.callLater(() => Qt.exit(1));
        }
    }
}
