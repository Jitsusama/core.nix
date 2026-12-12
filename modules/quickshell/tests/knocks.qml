// Drives the knock for a message to Joel (modules/quickshell/Knocks.qml)
// through what holds it, with niri, the shell's options, held notices and
// what the sessions say of him stood in for. Its first knock is made on
// the shell's own clocks, the two a desktop runs, and the rest at a time
// the cases say (`time`, and `ahead` for the wall's clock), so a burst
// is the cases' two seconds and never the builder's: it sounds where
// nothing holds, asking the calls
// program first; held notices, his away mark, his locked screen and his keys an
// hour still each hold it, as they hold the want bell, where held
// notices alone did and it sounded at his desk with him away
// (2026-12-12); the safe word knocks at a locked screen, the calls
// program unasked; a burst knocks once, two at one moment too, and one
// two seconds on knocks again, and one held says one line, each kind
// keeping its own burst, so a knock held takes no sound from the safe
// word or from a message after the hold lifts, and says its line inside
// a sound's two seconds, and a message that sounded takes none from the
// safe word behind it, heard alone or with a message, while a message
// behind the safe word's sound makes no second; a notice that isn't
// to him, or no sound set, makes none and spends no burst; and a burst
// is what both clocks call one, so a sleep, a wall clock set back, a
// running clock gone back or stood still, a clock that answers nothing
// and one whose read throws each knock, the last two behind a line
// that says the clock went unread, and neither moves the burst that
// stood, so a good read behind one is still held to it; and a message
// held while the clock's read throws says that line and then its own.
// The `the-knock-is-held-as-the-bell-is` check reads the lines this
// shell says after it, in the order the cases make them
// (knocks-said.sh).
import qs
import Quickshell
import QtQuick
import KeyTimes
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The time the cases say it is on the clock that runs, which
    // Knocks.qml makes each knock at.
    property real time: 100000
    // How far ahead of it the wall's clock reads: a sleep moves it on,
    // and it is set, back as well as on.
    property real ahead: 1700000000000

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

    // The clock the cases say the time on, once the first knock is made.
    readonly property var stood: () => ({ ran: root.time, wall: root.time + root.ahead })

    // What `run` answers, or what it threw as a word, so a row whose
    // knock throws names what it held and the knocks after it in the
    // row are still made.
    function tried(run) {
        try {
            return run();
        } catch (error) {
            return `threw: ${error.message}`;
        }
    }

    // The same with one thing holding it: `set` holds and lets go.
    function heldBy(set) {
        set(true);
        const spawned = chimed(true, false);
        set(false);
        return spawned;
    }

    // The clocks a desktop runs were run by no case, each setting its
    // own first, so one that answered nothing, or seconds, or the wall's
    // time alone, which is set back and held every knock until it came
    // round again, passed them all (a council, 2026-12-12). This one
    // knock is made on them: the burst it begins is kept from a moment
    // on the shell's running clock and on the wall's, and the running
    // clock has moved on by the time it is read again: one read once
    // and kept is inside every burst, so a burst is told by the wall's
    // clock alone, and a stamp left ahead of that holds his safe word
    // again. The wall's half is held to move on too: one read once as
    // the singleton is made passed (a council, 2026-12-12). It steps in
    // whole milliseconds, so the case turns until the wall's own clock
    // has stepped, however long that takes, and never until a time: a
    // slow machine only turns fewer times.
    function ownClock() {
        const before = [KeyTimes.now(), Date.now()];
        const spawned = chimed(true, false);
        const began = Knocks.last.knock ?? {};
        let turns = 0;
        while (Date.now() === began.wall)
            turns += 1;
        const after = Knocks.clock() ?? {};
        Expect.same("on the clocks a desktop runs a message knocks, and its burst is kept "
            + "from that moment on the shell's running clock and on the wall's, both "
            + "moving on after",
            [spawned, began.ran >= before[0] && began.ran <= KeyTimes.now(),
                began.wall >= before[1] && began.wall <= Date.now(), after.ran > began.ran,
                after.wall > began.wall, turns >= 0],
            [[root.knock], true, true, true, true, true]);
    }

    // The two clocks, one against the other. A burst is what both call
    // one: the running clock stands still while the machine sleeps, so
    // by it alone a knock up to two seconds after a wake made no sound
    // and no line, his safe word's too, and by the wall's alone a clock
    // set back held every knock until it came round again (councils,
    // 2026-12-12). Each fault here knocks, and the knock it makes begins
    // a burst as any does. Read after the cases that count every sound.
    function clocks() {
        const alarm = root.alarm;
        const slept = chimed(false, true);
        root.ahead += 3600000;
        Expect.same("his safe word half a second of running time behind its own knock "
            + "knocks where the machine slept an hour between, and one behind that "
            + "makes no second",
            [slept, chimed(false, true, 500), chimed(false, true, 1)], [[alarm], [alarm], []]);
        const set = chimed(false, true);
        root.ahead -= 5000;
        Expect.same("and where the wall's clock was set back between",
            [set, chimed(false, true, 1), chimed(false, true, 1)], [[alarm], [alarm], []]);
        // The wall's clock goes on as the running one goes back, so it
        // reads the same moment and says a burst: both gone back
        // together, the wall's alone made this knock, and no case held
        // the running clock's own going back (a council, 2026-12-12).
        const gone = chimed(false, true);
        root.ahead += 5000;
        Expect.same("a running clock gone back alone knocks, the wall's standing at the "
            + "burst's own moment, and the burst that begins is kept from where it "
            + "went back to",
            [gone, chimed(false, true, -5000), chimed(false, true, 1)],
            [[alarm], [alarm], []]);
        const still = chimed(false, true);
        root.ahead += 2000;
        Expect.same("a running clock that stands still knocks again once the wall's says "
            + "two seconds, and not before they are up again",
            [still, chimed(false, true, 0), chimed(false, true, 0)], [[alarm], [alarm], []]);
        unread();
    }

    // A clock that goes unread. Each knock made on one sounds, and
    // none moves the burst that stood: stamped with no time, one
    // failed read wiped it, and the good read behind it knocked a
    // third time with nothing to say why (a council, 2026-12-12). The
    // burst that stands as these begin is the last case's, begun at
    // this very moment on the cases' clock.
    function unread() {
        const alarm = root.alarm;
        Knocks.clock = () => undefined;
        const nothing = [chimed(false, true, 0), chimed(false, true, 0)];
        Knocks.clock = root.stood;
        Expect.same("a clock that answers nothing knocks every time, and a good read a "
            + "moment behind them is still inside the burst that stood",
            nothing.concat([chimed(false, true, 1)]), [[alarm], [alarm], []]);
        // Thrown out of the knock, a clock's fault left no sound and no
        // line of the knock's own, and what the notice does after its
        // knock went undone (a council, 2026-12-12).
        const throws = () => {
            throw new Error("no clock");
        };
        const began = chimed(false, true);
        Knocks.clock = throws;
        const thrown = tried(() => chimed(false, true, 100));
        Knocks.clock = root.stood;
        Expect.same("and so does one whose read throws, the burst a good read began "
            + "standing through it",
            [began, thrown, chimed(false, true, 100)], [[alarm], [alarm], []]);
        // A knock held makes no sound, so the line for the clock may
        // not say one was made: it said "this knock sounds" above the
        // line that said it was held (a council, 2026-12-12). Only
        // knocks-said.sh tells the two lines.
        Sessions.behindTheLock = true;
        Knocks.clock = throws;
        const held = tried(() => chimed(true, false));
        Knocks.clock = root.stood;
        Sessions.behindTheLock = false;
        Expect.same("a message held while the clock's read throws makes no sound", held, []);
    }

    function cases() {
        const knock = root.knock;
        const alarm = root.alarm;
        Expect.same("a message to him knocks, unless the calls program says a call",
            chimed(true, false), [knock]);
        Expect.same("one at the very moment of it and one inside two seconds of it make no "
            + "sound, and one two seconds on from the first knocks again, those between "
            + "having moved no burst",
            [chimed(true, false, 0), chimed(true, false, 1999), chimed(true, false, 1)],
            [[], [], [knock]]);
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
        // its own burst. The last here is held inside the two seconds
        // of his safe word's knock, its own burst over: only its line
        // (knocks-said.sh) tells it from one that waited on the sound's
        // burst and said nothing.
        Sessions.behindTheLock = true;
        Expect.same("behind a message held at a locked screen, his safe word knocks, the "
            + "calls program unasked, a burst of either makes one, and a message behind "
            + "that knock is held as any is",
            [chimed(true, false), chimed(true, false, 1), chimed(false, true, 1),
                chimed(false, true, 1), chimed(true, false, 1998)],
            [[], [], [alarm], [], []]);
        const held = chimed(true, false);
        Sessions.behindTheLock = false;
        const freed = chimed(true, false, 1);
        // Held inside the two seconds of the message that just knocked,
        // its own burst over, and said as held all the same.
        Sessions.behindTheLock = true;
        const behind = chimed(true, false, 1999);
        Sessions.behindTheLock = false;
        Expect.same("a message held spends no sound's burst: a moment on, the lock off, "
            + "one knocks, and one held behind that knock makes no sound",
            [held, freed, behind], [[], [knock], []]);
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
        // The two heard as one are his safe word's knock, held to its
        // burst alone: read as a message's, the stop's own notice and
        // the line that said it, heard together a moment behind another
        // message's knock, would make no sound.
        Expect.same("the two heard as one knock behind a message that knocked, and a "
            + "message behind them makes no sound",
            [chimed(true, false), chimed(true, true, 1), chimed(true, true),
                chimed(true, false, 1)],
            [[knock], [alarm], [alarm], []]);
        Expect.same("a notice that isn't to him makes no sound and spends no burst: a "
            + "message a moment on knocks",
            [chimed(false, false), chimed(true, false, 1)], [[], [knock]]);
        Expect.same("with no sound set, or none said, nothing knocks, his safe word's "
            + "notice neither, and neither spends a burst: with one set, a message inside "
            + "two seconds of both knocks",
            [soundless(""), soundless(null)], [[[], [], [knock]], [[], [], [knock]]]);
        // Read as the cases end, and not a turn of the loop later: a
        // knock kept for a timer would not be seen here.
        Expect.same("none is knocked as a hold lifts: every sound made is one a case read, "
            + "in the order the cases made them",
            Niri.spawns, [knock, knock, knock, alarm, knock, knock, alarm, knock, alarm,
                alarm, knock, alarm, alarm, knock, knock, knock]);
    }

    // What a message and his safe word's notice spawn with `sound` as
    // the sound set, a moment apart, and then a message a moment behind
    // them with the sound set again: inside two seconds of both, so a
    // burst either spent would take its knock.
    function soundless(sound) {
        const sounds = Options.sounds;
        Options.sounds = { addressed: sound, calls: "on-a-call", player: "play" };
        const made = [chimed(true, false), chimed(false, true, 1)];
        Options.sounds = sounds;
        return made.concat([chimed(true, false, 1)]);
    }

    // Quickshell hears an exit only once its shell is made, so the exit
    // waits for the event loop, where Expect.run would exit as the cases
    // return and never be heard.
    Component.onCompleted: {
        try {
            ownClock();
            Knocks.last = ({});
            Knocks.clock = root.stood;
            cases();
            bursts();
            clocks();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
