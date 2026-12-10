// Drives when For You (modules/quickshell/launcher/Now.qml) places the time
// and the date, through Quickshell itself. Placing them makes Time's and
// Today's rows, so an opening into a place that shows none of Now's rows
// leaves them until Now is wanted, where every opening once made all 17
// as it began (H6EDLC, 2026-11-11), and Now's rows, opened onto or come
// to, place them once, and only once a minute has turned since they were
// placed: an opening into For You that wasn't yet asleep made all 17
// again as Now's rows were come to, with no minute turned (2026-11-12).
// A walk from outside, as a terminal reads Date, places them as it begins
// and again, shut, as it ends, so no showing keeps a row the walk made.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import QtQuick
import "launcher" as Launcher
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The launcher as Now reads it, shut, wanting Now's rows only as said
    // or while a walk runs (Wanted.js), counting each time it's asked to
    // place the time, and the date.
    QtObject {
        id: theLauncher

        property bool open: false
        property bool wanting: false
        property bool cataloguing: false
        property bool walking: false
        property var held: []
        readonly property var sources: []
        property int placed: 0
        property int dated: 0

        function wants(source) {
            return wanting || cataloguing;
        }
        function resolved(id) {
            if (id === "time")
                placed += 1;
            if (id === "today")
                dated += 1;
            return null;
        }
    }

    Launcher.Now {
        id: now

        launcher: theLauncher
        settings: ({ name: "on" })
    }

    // The start's own placing is let through first: the cases begin only
    // once it has placed the time (timedMinute), however late a loaded
    // builder runs it. The cases read the wall clock's minute, so one begun
    // in a minute's last seconds would see it turn and rightly place the
    // time again: begun then, as the clock reads when they begin rather
    // than when this was made, they wait for the next minute's start
    // instead, and take the time as placed in that minute (intoAPlace). A
    // timer made with this file once fired after the minute it was meant
    // for had turned, on a loaded builder (gate af3, 2026-11-12). Nor do
    // they begin in a minute's first seconds, since the clock's turn may be
    // heard late and rightly makes the time stale: begun just past one,
    // the case placed it once more (2RCBOJ's gate, 2026-11-12).
    Timer {
        id: begin

        running: true
        interval: 100
        onTriggered: root.intoAPlace()
    }

    function intoAPlace() {
        const into = Date.now() % 60000;
        if (now.timedMinute < 0 || into < 5000 || into > 50000) {
            begin.interval = now.timedMinute < 0 ? 100 : (into < 5000 ? 5100 : 65100) - into;
            begin.start();
            return;
        }
        try {
            // As retime leaves it: placed this minute, and not stale from a
            // turn heard while the case waited.
            now.timedMinute = now.minuteNow();
            now.timeStale = false;
            theLauncher.placed = 0;
            theLauncher.open = true;
            Expect.same("opened into a place, it places no time", theLauncher.placed, 0);
            // The clock's turn to this minute heard only now, late, as a
            // loaded builder hears it.
            now.minuteTurned();
            Expect.same("a turn heard after the time was placed leaves it fresh",
                now.timeStale, false);
            theLauncher.wanting = true;
            cameToNow.start();
        } catch (error) {
            Expect.fail(error.message ?? error);
        }
    }

    // Wanted within the minute the start placed it in, nothing is stale.
    Timer {
        id: cameToNow

        interval: 50
        onTriggered: {
            try {
                Expect.expect("come to Now's rows within the minute, it places no time",
                    theLauncher.placed === 0, `placed ${theLauncher.placed}, stale `
                        + `${now.timeStale}, minute ${now.timedMinute} of ${now.minuteNow()}`);
                theLauncher.wanting = false;
                theLauncher.open = false;
                theLauncher.open = true;
                now.timedMinute -= 1;
                theLauncher.wanting = true;
                cameOn.start();
            } catch (error) {
                Expect.fail(error.message ?? error);
            }
        }
    }

    // Wanted a minute after it was placed, it places the time on its next
    // turn.
    Timer {
        id: cameOn

        interval: 50
        onTriggered: {
            try {
                Expect.expect("come to Now's rows a minute on, it places the time",
                    theLauncher.placed >= 1, `placed ${theLauncher.placed}`);
                theLauncher.open = false;
                theLauncher.placed = 0;
                theLauncher.open = true;
                Expect.same("opened onto Now's rows within the minute, it places no time",
                    theLauncher.placed, 0);
                theLauncher.open = false;
                // As if it were placed in the minute before this one.
                now.timedMinute -= 1;
                // A turn heard while it isn't wanted, placed in the minute
                // before, leaves it stale.
                theLauncher.wanting = false;
                now.minuteTurned();
                Expect.same("a turn heard after the minute it was placed in leaves it stale",
                    now.timeStale, true);
                theLauncher.wanting = true;
                theLauncher.open = true;
                Expect.same("opened onto Now's rows a minute on, it places the time once",
                    theLauncher.placed, 1);
                // Walked from outside while shut, as a terminal reads Date,
                // within the minute it was placed in.
                theLauncher.open = false;
                theLauncher.wanting = false;
                theLauncher.placed = 0;
                theLauncher.dated = 0;
                theLauncher.cataloguing = true;
                Expect.same("walked from outside, it places the time as the walk begins",
                    theLauncher.placed, 1);
                Expect.same("walked from outside, it places the date as the walk begins",
                    theLauncher.dated, 1);
                theLauncher.cataloguing = false;
                Expect.same("the walk over, it places the date shut again at once",
                    theLauncher.dated, 2);
                Expect.same("the walk over, nothing it placed is left stale", now.timeStale,
                    false);
                // Now's rows shown, and settled, before a walk.
                theLauncher.open = true;
                theLauncher.wanting = true;
                shownThenWalked.start();
            } catch (error) {
                Expect.fail(error.message ?? error);
            }
        }
    }

    // Walked while Now's rows are shown, settled first so that coming to
    // them places nothing of its own.
    Timer {
        id: shownThenWalked

        interval: 50
        onTriggered: {
            try {
                theLauncher.placed = 0;
                theLauncher.cataloguing = true;
                theLauncher.cataloguing = false;
                walkedWhileShown.start();
            } catch (error) {
                Expect.fail(error.message ?? error);
            }
        }
    }

    // Walked while Now's rows are shown, they're placed again once the walk
    // is over, as the showing reads them, and not a third time after.
    Timer {
        id: walkedWhileShown

        interval: 50
        onTriggered: {
            try {
                Expect.same("walked while shown, it places the time again once it's over",
                    theLauncher.placed, 2);
                Qt.exit(0);
            } catch (error) {
                Expect.fail(error.message ?? error);
            }
        }
    }
}
