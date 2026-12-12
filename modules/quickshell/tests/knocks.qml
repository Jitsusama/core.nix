// Drives the knock for a message to Joel (modules/quickshell/Knocks.qml)
// through what holds it, with niri, the shell's options, held notices and
// what the sessions say of him stood in for: it sounds where nothing
// holds, asking the calls program first; held notices, his away mark, his
// locked screen and his keys an hour still each hold it, as they hold the
// want bell, where held notices alone did and it sounded at his desk with
// him away (2026-12-12); the safe word knocks at a locked screen, the
// calls program unasked; a burst knocks once, and one held says one
// line, each kind keeping its own burst, so a knock held takes no sound
// from the safe word or from a message after the hold lifts; and a
// notice that isn't to him, or no sound set, makes none and holds none
// after it. The `the-knock-is-held-as-the-bell-is` check reads the lines
// this shell says after it, in the order the cases make them
// (knocks-said.sh).
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    // What one chime spawned, every burst forgotten first, so none is
    // taken for a burst's second however soon it comes.
    function chimed(chimes, alarms) {
        const before = Niri.spawns.length;
        Knocks.last = ({});
        Knocks.chime(chimes, alarms);
        return Niri.spawns.slice(before);
    }

    // The same with one thing holding it: `set` holds and lets go.
    function heldBy(set) {
        set(true);
        const spawned = chimed(true, false);
        set(false);
        return spawned;
    }

    function cases() {
        const played = 'exec "$2" --volume=0.4 "$3"';
        const knock = ["sh", "-c", `"$1" || ${played}`, "chime", "on-a-call", "play",
            "knock.oga"];
        const alarm = ["sh", "-c", played, "chime", "on-a-call", "play", "knock.oga"];
        // When each was made is read against the clock as the cases
        // began, never against a time gone by since.
        const began = Date.now();
        Expect.same("a message to him knocks, unless the calls program says a call",
            chimed(true, false), [knock]);
        Expect.same("when it knocked is kept, which is what makes a burst knock once",
            Knocks.last.knock >= began, true);
        Expect.same("held notices, his away mark, his locked screen and his keys an hour "
            + "still each hold it",
            [heldBy(on => { Quiet.on = on; }), heldBy(on => { Sessions.markedAway = on; }),
                heldBy(on => { Sessions.behindTheLock = on; }),
                heldBy(on => { Sessions.stillAnHour = on; })],
            [[], [], [], []]);
        Expect.same("when one was held is kept apart from when one knocked, so a burst "
            + "held is said once and spends no sound's burst",
            [Knocks.last.held >= began, "knock" in Knocks.last], [true, false]);
        // One burst, every chime of it inside the two seconds, no burst
        // forgotten between: a knock held stamped the one time every
        // knock was held to, so his safe word right behind a message
        // held at a locked screen made no sound and no line, and so
        // did a message once the screen was unlocked (a council,
        // 2026-12-12). Each kind keeps its own burst.
        const before = Niri.spawns.length;
        Knocks.last = ({});
        Sessions.behindTheLock = true;
        for (const [chimes, alarms] of [[true, false], [true, false], [false, true],
            [false, true]])
            Knocks.chime(chimes, alarms);
        Sessions.behindTheLock = false;
        Knocks.chime(true, false);
        Knocks.chime(true, false);
        Expect.same("behind a message held at a locked screen, his safe word knocks, the "
            + "calls program unasked, and a message knocks once the lock is off; a burst "
            + "of each knocks once",
            Niri.spawns.slice(before), [alarm, knock]);
        Expect.same("a notice that isn't to him makes no sound, and holds none after it",
            [chimed(false, false), Knocks.last], [[], {}]);
        Options.sounds = { addressed: null, calls: "on-a-call", player: "play" };
        Expect.same("with no sound set nothing knocks, his safe word's notice neither",
            [chimed(true, false), chimed(false, true), Knocks.last], [[], [], {}]);
        Expect.same("nothing held was knocked later: every sound made is one a case read",
            Niri.spawns.length, 3);
    }

    // Quickshell hears an exit only once its shell is made, so the exit
    // waits for the event loop, where Expect.run would exit as the cases
    // return and never be heard.
    Component.onCompleted: {
        try {
            cases();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
