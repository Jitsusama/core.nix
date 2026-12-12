// Drives the knock for a message to Joel (modules/quickshell/Knocks.qml)
// through what holds it, with niri, the shell's options, held notices and
// what the sessions say of him stood in for: it sounds where nothing
// holds, asking the calls program first; held notices, his away mark, his
// locked screen and his keys an hour still each hold it, as they hold the
// want bell, where held notices alone did and it sounded at his desk with
// him away (2026-12-12); the safe word knocks at a locked screen, the
// calls program unasked; a burst knocks once; and a notice that isn't to
// him, or no sound set, makes none and holds none after it. The
// `the-knock-is-held-as-the-bell-is` check counts the lines this shell
// says after it, one for each knock and each one held (knocks-said.sh).
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    // What one chime spawned, the last knock forgotten first, so none is
    // taken for a burst's second however soon it comes.
    function chimed(chimes, alarms) {
        const before = Niri.spawns.length;
        Knocks.last = 0;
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
        // When each was made is read against the clock as the cases
        // began, never against a time gone by since.
        const began = Date.now();
        Expect.same("a message to him knocks, unless the calls program says a call",
            chimed(true, false), [knock]);
        Expect.same("when it knocked is kept, which is what makes a burst knock once",
            Knocks.last >= began, true);
        Expect.same("held notices, his away mark, his locked screen and his keys an hour "
            + "still each hold it",
            [heldBy(on => { Quiet.on = on; }), heldBy(on => { Sessions.markedAway = on; }),
                heldBy(on => { Sessions.behindTheLock = on; }),
                heldBy(on => { Sessions.stillAnHour = on; })],
            [[], [], [], []]);
        Expect.same("when one was held is kept as a knock's is, so a burst held is said once",
            Knocks.last >= began, true);
        Sessions.behindTheLock = true;
        Expect.same("the safe word knocks at a locked screen, the calls program unasked",
            chimed(false, true), [["sh", "-c", played, "chime", "on-a-call", "play",
                "knock.oga"]]);
        Sessions.behindTheLock = false;
        Expect.same("it knocks again once nothing holds", chimed(true, false), [knock]);
        // A knock later than now stands for one made a moment ago,
        // whatever the clock reads by the next line.
        const before = Niri.spawns.length;
        Knocks.last = Date.now() + 3600000;
        Knocks.chime(true, false);
        Expect.same("a burst knocks once", Niri.spawns.length, before);
        Expect.same("a notice that isn't to him makes no sound, and holds none after it",
            [chimed(false, false), Knocks.last], [[], 0]);
        Options.sounds = { addressed: null, calls: "on-a-call", player: "play" };
        Expect.same("with no sound set nothing knocks, his safe word's notice neither",
            [chimed(true, false), chimed(false, true), Knocks.last], [[], [], 0]);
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
