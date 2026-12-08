pragma Singleton
// What For You holds that waits on Joel, counted once (pieces/Holding.js)
// for the two that say it: For You's own row (launcher/Now.qml's
// waitsNow) and the margin's tray (pieces/ForYou.qml), so they never say
// different numbers (Y2YBTS, 2026-11-09). The sessions, the to-dos and
// the notices it hears itself. The looks are the to-do daemon's stream
// (modules/to-do), which it holds here, so the tray lights for one left
// while the launcher is closed, as WCJQSG asked (2026-11-09): one Rust
// daemon per domain, heard, never a folder watched in the shell. Now
// takes them from it, with Joel's acts laid over them until the daemon
// says them too, and sets those that wait here, as it sets what the
// launcher's sources give, since only it holds those.
import qs
import Quickshell
import QtQuick
import "Hearing.js" as Hearing
import "launcher/LookWants.js" as LookWants
import "pieces/Holding.js" as Holding

Singleton {
    // What the agents left Joel to look at that waits, and what the
    // launcher's other sources give him to do, as Now last took them.
    property var looks: []
    property var given: []
    // The ids of the want-looks Joel answered and the node took, as Now last took them.
    property var wantsTaken: []
    // A session's own notices Now lists under its cell (Holding.js's joined).
    property var joined: []
    // How many of those counted sit inside rows Joel took out of For You
    // (launcher/Now.qml's takenOut), which the count leaves out, as Now
    // last worked it out.
    property int out: 0
    // How many of what it holds need Joel now, as Now last banded them
    // (launcher/Now.qml's needsNow): all but the looks and the things to
    // try that only wait. The tray lights for these and says their number.
    property int needs: 0
    // The looks' stream, which Now takes them from and asks to settle one.
    readonly property var lookStream: toDo

    // The to-do daemon's looks, each a look file whole, watched while the
    // shell runs; a change to the looks folder is told as it happens, so
    // nothing is polled and nothing wakes while none changes.
    Daemon {
        id: toDo

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        kind: "look"
        // Its watch is every look there is, so one held that it no longer
        // says went while the shell wasn't hearing.
        answersWhole: true
    }
    // A session whose want is a look, as a cloud room's session raises one, counts as the look
    // it is, once, and not at all while it asks nothing back, as a look from a file
    // (launcher/LookWants.js); read here, since Now sets only the looks from files.
    readonly property var wantLooks: LookWants.looks(Sessions.wanting)
    // Run as the notices' history is set while an opening listens, it says
    // what it took, so a stall keeping a line from notices names it
    // (Hearing.js's telling).
    readonly property var holds: {
        const from = Hearing.reading();
        const held = Holding.held({
            wanting: LookWants.asking(Sessions.wanting),
            toDo: WaitingOnYou.now,
            looks: looks.concat(wantLooks.waiting.filter(one => !wantsTaken.includes(one.id))),
            given: given,
            toReopen: Sessions.toReopen,
            notices: Notices.history,
            joined: joined,
            // The notices with a card up, those still open and not resting.
            onScreen: Object.keys(Notices.live).filter(id => !(id in Notices.resting))
        });
        Hearing.read(() => "For You's holding after", from);
        return held;
    }
    readonly property int count: Holding.count(holds, out)
}
