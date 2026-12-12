// Drives the knock for a message to Joel (modules/quickshell/Knocks.qml)
// through what holds it, with niri, the shell's options, held notices and
// what the sessions say of him stood in for, at a time the cases say
// (`time`), so a burst is the cases' two seconds and never the
// builder's: it sounds where nothing holds, asking the calls program
// first; held notices, his away mark, his locked screen and his keys an
// hour still each hold it, as they hold the want bell, where held
// notices alone did and it sounded at his desk with him away
// (2026-12-12); the safe word knocks at a locked screen, the calls
// program unasked; a burst knocks once and one two seconds on knocks
// again, and one held says one line, each kind keeping its own burst, so
// a knock held takes no sound from the safe word or from a message after
// the hold lifts, and a message that sounded takes none from the safe
// word behind it, while a message behind the safe word's sound makes no
// second; a clock set back mutes nothing; and a notice that isn't to
// him, or no sound set, makes none and spends no burst. The
// `the-knock-is-held-as-the-bell-is` check reads the lines this shell
// says after it, in the order the cases make them (knocks-said.sh).
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The time the cases say it is, which Knocks.qml makes each knock at.
    property real time: 100000

    readonly property string played: 'exec "$2" --volume=0.4 "$3"'
    readonly property var knock: ["sh", "-c", `"$1" || ${root.played}`, "chime",
        "on-a-call", "play", "knock.oga"]
    readonly property var alarm: ["sh", "-c", root.played, "chime", "on-a-call", "play",
        "knock.oga"]

    // What one chime spawned, `after` the one before it by that many
    // milliseconds: two seconds, where a case says no other, so it
    // begins a burst of its own.
    function chimed(chimes, alarms, after) {
        const before = Niri.spawns.length;
        root.time += after ?? 2000;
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
        const knock = root.knock;
        const alarm = root.alarm;
        Expect.same("a message to him knocks, unless the calls program says a call",
            chimed(true, false), [knock]);
        Expect.same("one inside two seconds of it makes no sound, and one two seconds on "
            + "from the first knocks again, the one between having moved no burst",
            [chimed(true, false, 1999), chimed(true, false, 1)], [[], [knock]]);
        Expect.same("held notices, his away mark, his locked screen and his keys an hour "
            + "still each hold it",
            [heldBy(on => { Quiet.on = on; }), heldBy(on => { Sessions.markedAway = on; }),
                heldBy(on => { Sessions.behindTheLock = on; }),
                heldBy(on => { Sessions.stillAnHour = on; })],
            [[], [], [], []]);
        // A knock held stamped the one time every knock was held to, so
        // his safe word right behind a message held at a locked screen
        // made no sound and no line, and so did a message once the
        // screen was unlocked (a council, 2026-12-12). Each kind keeps
        // its own burst.
        Sessions.behindTheLock = true;
        Expect.same("behind a message held at a locked screen, his safe word knocks, the "
            + "calls program unasked, and a burst of either makes one",
            [chimed(true, false), chimed(true, false, 1), chimed(false, true, 1),
                chimed(false, true, 1)],
            [[], [], [alarm], []]);
        const held = chimed(true, false);
        Sessions.behindTheLock = false;
        Expect.same("a message held spends no sound's burst: a moment on, the lock off, "
            + "one knocks",
            [held, chimed(true, false, 1)], [[], [knock]]);
    }

    // The bursts of two kinds, one against the other, and what spends
    // none.
    function bursts() {
        const knock = root.knock;
        const alarm = root.alarm;
        // A message that sounded took the safe word's knock behind it
        // while the two shared a burst, and nothing ran that order (a
        // council, 2026-12-12). The other way a message makes no second
        // sound: the stop's own notice and the line that said it come
        // together, and the one sound has told him.
        Expect.same("behind a message that knocked, his safe word knocks too; a message "
            + "inside the two seconds of his safe word's knock makes no sound, though its "
            + "own burst is over, and one past them knocks",
            [chimed(true, false), chimed(false, true, 1), chimed(true, false, 1999),
                chimed(true, false, 1)],
            [[knock], [alarm], [], [knock]]);
        Sessions.behindTheLock = true;
        const locked = chimed(true, true);
        Sessions.behindTheLock = false;
        Expect.same("a message and his safe word heard as one knock once, as his safe word "
            + "does, at a locked screen too",
            [chimed(true, true), locked], [[alarm], [alarm]]);
        // A burst said to begin later than now held every knock of its
        // kind until the clock passed it again, his safe word's too,
        // with no sound and no line (a council, 2026-12-12).
        const back = [chimed(false, true), chimed(false, true, -5000)];
        root.time += 5000;
        Expect.same("his safe word knocks though the clock was set back since its last",
            back, [[alarm], [alarm]]);
        Expect.same("a notice that isn't to him makes no sound and spends no burst: a "
            + "message a moment on knocks",
            [chimed(false, false), chimed(true, false, 1)], [[], [knock]]);
        const sounds = Options.sounds;
        Options.sounds = { addressed: "", calls: "on-a-call", player: "play" };
        const unset = [chimed(true, false), chimed(false, true)];
        Options.sounds = sounds;
        Expect.same("with no sound set nothing knocks, his safe word's notice neither, and "
            + "neither spends a burst: with one set, a message a moment on knocks",
            unset.concat([chimed(true, false, 1)]), [[], [], [knock]]);
        // Read as the cases end, and not a turn of the loop later: a
        // knock kept for a timer would not be seen here.
        Expect.same("none is knocked as a hold lifts: every sound made is one a case read, "
            + "in the order the cases made them",
            Niri.spawns, [knock, knock, alarm, knock, knock, alarm, knock, alarm, alarm,
                alarm, alarm, knock, knock]);
    }

    // Quickshell hears an exit only once its shell is made, so the exit
    // waits for the event loop, where Expect.run would exit as the cases
    // return and never be heard.
    Component.onCompleted: {
        try {
            Knocks.clock = () => root.time;
            cases();
            bursts();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
