// Hands what the key-times plugin keeps of the shell's own loop to the words
// an opening's line says of a stall (launcher/Thread.js's turned), in
// Quickshell itself, since the plugin's own test reads its answer in C++
// and the words' cases are given turns written by hand: a timer's handler
// holds the thread until the clock has moved a few milliseconds, which is
// all the time judged, a turn that held it being no shorter, and says the
// turn running; the timer after it runs in a later turn, by when the loop's
// own source has ended the first and kept it, and says it again from what is
// kept, the turn then running lying wholly past the span asked of. Between
// the two, what a kept opening's fill asks of the loop (launcher/WakeTurns.js's
// turnHeld, Launcher.qml's fillDue) is asked of the real one: the turn that
// held the thread says it has, and a wait of no interval begun in it ends
// in a later turn, the first by then ended and kept, where every turn named
// from then on began after the first ended. The
// plugin is made as this is loaded, as the shell makes it, since it hears
// of no turn that began before it was. It exits 0 once both hold, and
// otherwise 1, saying which didn't.
import Quickshell
import QtQuick
import KeyTimes
import "Thread.js" as Thread
import "WakeTurns.js" as WakeTurns
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The plugin made before any turn it is asked of: QML makes it at its first use.
    readonly property double made: KeyTimes.now()
    // How long the first handler holds the thread, and from when to when it did.
    readonly property double holds: 5
    property double from: 0
    property double to: 0

    // What the line would say of the span the thread was held for, and whether
    // that is one turn of no less than it was held.
    function said() {
        return Thread.turned({ turns: KeyTimes.heldTurns(from, to),
            since: KeyTimes.turnsKeptSince() }, from, to, () => "");
    }
    function oneTurn(words) {
        const read = /^; its loop held it in 1 turn of (\d+) ms$/u.exec(words);
        return read !== null && Number(read[1]) >= holds;
    }
    function stage(cases) {
        try {
            cases();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }

    Timer {
        interval: 1
        running: true
        onTriggered: root.stage(() => {
            root.from = KeyTimes.now();
            while (KeyTimes.now() - root.from < root.holds) {
                // Holds the thread, as a slow handler would.
            }
            root.to = KeyTimes.now();
            const running = root.said();
            Expect.expect("the turn that holds the thread now is said as one turn, as it runs",
                root.oneTurn(running), running);
            const held = WakeTurns.turnHeld(KeyTimes.heldTurns(KeyTimes.now(), Infinity));
            Expect.expect("asked from now on, the loop names the turn running, held as long as"
                + " the thread was", held >= root.holds, held);
            soon.start();
        })
    }
    // A wait of no interval, as the fill's is (Launcher.qml's fillTurn).
    WallTimer {
        id: soon

        interval: 0
        onTriggered: root.stage(() => {
            const first = KeyTimes.heldTurns(root.from, root.to);
            const again = KeyTimes.heldTurns(root.from, root.to);
            Expect.expect("a wait of no interval begun in a turn ends in a later one, the"
                + " first ended by then: asked twice, it ended when it ended",
                first.length === 1 && again.length === 1 && first[0][1] === again[0][1],
                JSON.stringify([first, again]));
            const since = KeyTimes.heldTurns(KeyTimes.now(), Infinity);
            Expect.expect("and every turn named from then on began after the first ended",
                since.every(turn => turn[0] >= root.to), JSON.stringify([since, root.to]));
            later.start();
        })
    }
    Timer {
        id: later

        interval: 1
        onTriggered: root.stage(() => {
            const kept = root.said();
            Expect.expect("a turn the loop has ended is kept, and said the same from what is kept",
                root.oneTurn(kept), kept);
            Qt.exit(0);
        })
    }
}
