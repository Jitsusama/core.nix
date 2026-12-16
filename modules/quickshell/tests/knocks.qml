// Drives the knock for a notice that needs Joel (modules/quickshell/Knocks.qml)
// through what holds it, with niri, the shell's options, held notices and
// what the sessions say of him stood in for. Its first knock is made on
// the shell's own clocks, the two a desktop runs, and the rest at a time
// the cases say (`time`, and `ahead` for the wall's clock), so a burst
// is the cases' two seconds and never the builder's: it sounds where
// nothing holds, the calls program unasked; held notices, his away mark, his locked screen and his keys an
// hour still each hold it, as they hold the want bell, where held
// notices alone did and it sounded at his desk with him away
// (2026-12-12); the safe word knocks at a locked screen; a burst
// knocks once, two at one moment too, and one
// two seconds on knocks again, and one held says one line, each kind
// keeping its own burst, so a knock held takes no sound from the safe
// word or from a message after the hold lifts, and says its line inside
// a sound's two seconds, and a message that sounded takes none from the
// safe word behind it, heard alone or with a message, while a message
// behind the safe word's sound makes no second; a notice that isn't
// to him, or no sound set, makes none and spends no burst; and a burst
// is what both clocks call one, so a sleep, a wall clock set back, a
// running clock gone back or stood still, a clock that answers nothing
// or a time on one clock alone, and one whose read throws, as it is
// called or as a time is read from it, each knock, those behind a line
// that says the clock went unread, and none moves the burst that
// stood, of his safe word, of a message that sounded or of one held,
// so a good read behind one is still held to it, each clock's time
// being read once a knock; with no burst standing the good read behind
// a failed one knocks too; and a message held while the clock's read
// throws says that line and then its own; and a knock that sounds tells
// the notices daemon which notices it sounded for, where one inside a
// burst, one held, his safe word's and one made while a call is heard
// tell it nothing; and a call heard on this machine holds a knock, said
// as held by it, and as it ends one knock is made for what came in it
// that is still unread and chimed or is of his kind needs, told to the
// daemon with those notices' numbers, held then as any knock is, and
// never made twice.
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

    // The one sound a knock is, a message's and his safe word's alike:
    // the journal's lines tell the two apart (knocks-said.sh). A
    // message's asked the calls program first and played only where
    // that said no call, so the shell never knew whether one sounded.
    readonly property var knock: ["play", "--volume=0.4", "knock.oga"]
    readonly property var alarm: root.knock

    // What the notices daemon was told sounded by `run`'s knocks, each
    // telling a list of its notices' numbers (Notices.qml, stood in).
    function toldBy(run) {
        const before = Notices.told.length;
        run();
        return Notices.told.slice(before);
    }

    // The notices daemon knocks once for a conversation while its letter
    // lies unread, and goes by the shell's word that a knock sounded
    // (modules/notices' daemon.rs): told of one that made no sound, it
    // kept a run of messages silent that he never heard. So only a knock
    // whose player was started tells it, with the numbers the journal's
    // line names; his safe word's marks nothing; and one made while a
    // call is heard on this machine makes no sound and tells nothing,
    // until the call ends and one knock is made for it.
    function tells() {
        Knocks.last = ({});
        Expect.same("a knock that sounds tells the notices daemon which notices it "
            + "sounded for",
            toldBy(() => chimed(true, false)), [[7]]);
        Expect.same("one inside a burst, one held at a locked screen and his safe word's "
            + "knock tell the notices daemon nothing",
            toldBy(() => {
                chimed(true, false, 0);
                heldBy(on => { Sessions.behindTheLock = on; });
                chimed(false, true);
            }), []);
        CallHeard.on = true;
        const inCall = [];
        const toldInCall = toldBy(() => inCall.push(chimed(true, false)));
        Expect.same("a knock made while a call is heard makes no sound, and tells the "
            + "notices daemon nothing",
            [inCall, toldInCall], [[[]], []]);
        Expect.same("as the call ends one knock is made for the notice it held, which the "
            + "notices daemon is told of",
            ended(), [[root.knock], [[7]]]);
        Expect.same("once the call is heard no more, a knock that sounds tells it again",
            toldBy(() => chimed(true, false)), [[7]]);
    }

    // What a call's end spawned and told the notices daemon, two
    // seconds after the knock before it.
    function ended() {
        const before = Niri.spawns.length;
        root.time += 2000;
        const told = toldBy(() => { CallHeard.on = false; });
        return [Niri.spawns.slice(before), told];
    }

    // What a call that hears `come` and then ends spawned and told the
    // notices daemon: what was spawned while it was on, then at its
    // end. Each of `come` is the notices that chime and those of his
    // kind needs that came with them, two seconds apart.
    function call(come, read) {
        Notices.read = [];
        CallHeard.on = true;
        const before = Niri.spawns.length;
        const told = toldBy(() => {
            for (const [chimes, needing] of come) {
                root.time += 2000;
                Knocks.chime(false, chimes, needing);
            }
        });
        const during = [Niri.spawns.slice(before), told];
        Notices.read = read;
        return [during, ended()];
    }

    // A call holds the knock of what comes in it, as it holds its card
    // (Joel, 2026-12-15: "silence the bell in calls for sure"), and
    // nothing told him of those once it ended: the daemon keeps a
    // conversation to one knock while its letter lies unread, so the
    // lines behind a first one held made no sound after the call
    // either. One knock as it ends is for all that came in it and
    // still lies unread: what chimed, and what is of his kind needs,
    // which a conversation knocked for before the call no longer
    // chimes for.
    function callEnds() {
        const knock = root.knock;
        const quiet = [[], []];
        Knocks.last = ({});
        Expect.same("three that came in a call, two that chimed and one of his kind "
            + "needs that didn't, make no sound in it and one knock as it ends, which "
            + "the notices daemon is told of with all three",
            call([[[7], []], [[], [8]], [[9], []]], []), [quiet, [[knock], [[7, 8, 9]]]]);
        Expect.same("one he read before the call ended is no part of that knock, one said "
            + "again in the call is in it once, and with all of them read none is made",
            [call([[[7], []], [[9], [8]], [[7], []]], [8]),
                call([[[7], []], [[9], []]], [7, 9])],
            [[quiet, [[knock], [[7, 9]]]], [quiet, quiet]]);
        Expect.same("a call that ends with nothing come in it, the one before it knocked "
            + "for, makes no knock",
            call([], []), [quiet, quiet]);
        Sessions.behindTheLock = true;
        const locked = call([[[7], []]], []);
        Sessions.behindTheLock = false;
        root.time += 2000;
        Expect.same("a call that ends at a locked screen holds its knock as any is held, "
            + "and none is made for it once the lock lifts or as a later call ends",
            [locked, call([], [])], [[quiet, quiet], [quiet, quiet]]);
        CallHeard.on = true;
        const word = chimed(true, true);
        Expect.same("his safe word knocks in a call, and a message heard with it is his "
            + "safe word's knock, with none made for it as the call ends",
            [word, ended()], [[knock], quiet]);
        root.time += 2000;
        Knocks.chime(false, [], [8]);
        Expect.same("one of his kind needs that comes with no call on is knocked for at "
            + "no call's end",
            call([], []), [quiet, quiet]);
    }

    // What one chime spawned, `after` the one before it by that many
    // milliseconds: two seconds, where a case says no other, so it
    // begins a burst of its own.
    function chimed(chimes, alarms, after) {
        const before = Niri.spawns.length;
        root.time += after ?? 2000;
        Knocks.chime(alarms, chimes ? [7] : []);
        return Niri.spawns.slice(before);
    }

    // The clock the cases say the time on, once the first knock is made.
    readonly property var stood: () => ({ ran: root.time, wall: root.time + root.ahead })

    // A clock whose read throws.
    readonly property var failing: () => {
        throw new Error("no clock");
    }

    // The most turns ownClock gives the wall's clock to step in.
    readonly property int most: 10000000

    // What a knock spawns `after` the one before it with `clock` as the
    // knock's clock, the cases' own put back behind it: his safe
    // word's, or a `message`'s.
    function on(clock, after, message) {
        Knocks.clock = clock;
        const spawned = tried(() => chimed(message === true, message !== true, after));
        Knocks.clock = root.stood;
        return spawned;
    }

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
    // has stepped, ten million turns at most and never until a time: a
    // slow machine only turns fewer times, and a wall's clock that
    // steps in none of them is said as that, where the check's own
    // minute ended the case with no word. The wall's half is held to
    // be read anew and not to have gone on, since the wall's clock is
    // set, back as well as on (a later council, that day).
    function ownClock() {
        const before = [KeyTimes.now(), Date.now()];
        const spawned = chimed(true, false);
        const began = Knocks.last.knock ?? {};
        let turns = 0;
        while (Date.now() === began.wall && turns < root.most)
            turns += 1;
        Expect.same("the wall's own clock stepped inside the ten million turns this case "
            + "gives it, as it must before the knock's clock is read again",
            Date.now() !== began.wall, true);
        const after = Knocks.clock() ?? {};
        Expect.same("on the clocks a desktop runs a message knocks, and its burst is kept "
            + "from that moment on the shell's running clock and on the wall's, the "
            + "running one gone on when read again and the wall's read anew",
            [spawned, began.ran >= before[0] && began.ran <= KeyTimes.now(),
                began.wall >= before[1] && began.wall <= Date.now(), after.ran > began.ran,
                after.wall !== began.wall],
            [[root.knock], true, true, true, true]);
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
        const began = chimed(false, true);
        Expect.same("and so does one whose read throws, the burst a good read began "
            + "standing through it",
            [began, on(root.failing, 100), chimed(false, true, 100)], [[alarm], [alarm], []]);
        halves();
        once();
        kinds();
        heldUnread();
    }

    // A time on one clock alone, which is all a desktop's clock can
    // answer of no time: it answers both halves always, so one of them
    // no number is the fault it has. Driven with nothing alone, a
    // knock that asked only whether the clock answered passed every
    // case, kept the half moment as the burst's, and every knock
    // behind it sounded (a council, 2026-12-12). knocks-said.sh reads
    // which clock each line says gave no time.
    function halves() {
        const alarm = root.alarm;
        const began = chimed(false, true);
        const made = [on(() => ({ ran: root.time }), 1),
            on(() => ({ ran: NaN, wall: root.time + root.ahead }), 1), on(() => ({}), 1)];
        Expect.same("a clock that answers a time on one clock alone, or on neither, knocks "
            + "as one that answers nothing does, and a good read a moment behind the "
            + "three is still inside the burst that stood",
            [began].concat(made, [chimed(false, true, 1)]),
            [[alarm], [alarm], [alarm], [alarm], []]);
    }

    // Each clock's time is read once a knock. Judged and then read
    // again from what the clock answered, a time that threw at a later
    // read threw out of the knock, and one that changed between was
    // kept as it had not been judged (a council, 2026-12-12).
    function once() {
        const alarm = root.alarm;
        let reads = 0;
        const counted = () => ({
            get ran() {
                reads += 1;
                return root.time;
            },
            get wall() {
                reads += 1;
                return root.time + root.ahead;
            }
        });
        const read = on(counted);
        const fails = () => ({
            get ran() {
                throw new Error("no running clock");
            },
            wall: root.time + root.ahead
        });
        Expect.same("a knock reads each clock's time once, and a time that throws as it "
            + "is read knocks behind its line, the burst standing through it",
            [read, reads, on(fails, 1), chimed(false, true, 1)], [[alarm], 2, [alarm], []]);
    }

    // The burst a failed read leaves is each kind's own. Only his safe
    // word's was read behind one, so a knock that kept it for that
    // kind alone passed (a council, 2026-12-12). And with no burst
    // standing a failed read begins none: the good read behind it
    // knocks too, two sounds a moment apart, which is what failing on
    // the knock's side costs, and no case counted it.
    function kinds() {
        const knock = root.knock;
        const alarm = root.alarm;
        const began = chimed(true, false);
        Expect.same("a message whose read throws knocks, the calls program asked, and one "
            + "a moment behind it is inside the burst the message before both began",
            [began, on(root.failing, 1, true), chimed(true, false, 1)], [[knock], [knock], []]);
        Knocks.last = ({});
        Expect.same("with no burst standing a read that throws knocks and begins none, so "
            + "the good read a moment behind it knocks too, and one behind that makes "
            + "no second",
            [on(root.failing), chimed(false, true, 1), chimed(false, true, 1)],
            [[alarm], [alarm], []]);
    }

    // A knock held makes no sound, so the line for the clock may not
    // say one was made: it said "this knock sounds" above the line
    // that said it was held (a council, 2026-12-12). A held burst is
    // of its line, so only knocks-said.sh tells these three apart: the
    // first says it was held, the second the clock's line and then its
    // own, and the third none, inside the burst the first began.
    function heldUnread() {
        Sessions.behindTheLock = true;
        const made = [chimed(true, false), on(root.failing, 100, true), chimed(true, false, 100)];
        Sessions.behindTheLock = false;
        Expect.same("a message held while the clock's read throws makes no sound, and "
            + "neither does one held before it or behind it",
            made, [[], [], []]);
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
        Options.sounds = { addressed: sound, player: "play" };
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
            tells();
            callEnds();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
