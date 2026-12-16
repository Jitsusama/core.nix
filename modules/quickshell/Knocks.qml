pragma Singleton
// The knock for a notice that needs Joel: a message to him, or a meeting
// he's in with others starting. One the notices daemon says chimes, as
// its card shows or as it's raised, knocks once, softly
// (jitsusama.quickshell.sounds.addressed): Slack's every other notice
// comes without a sound, so this is how he knows one's for him (Joel,
// 2026-11-12: "the slack sound is the only way i notice"). Never while a
// call is on, and once for a burst, so three lines sent together knock
// once, as does one behind his safe word's knock. One the daemon says
// `alarms`, someone stopping his agents with his safe word, knocks
// whatever holds, and the calls program isn't asked.
//
// It is held by what holds the want bell, read where the bell reads it
// (Sessions.qml's sounds): held notices, his away mark, his locked screen
// and his keys an hour still. Held notices alone held it while it lived
// in Notices.qml, where nothing of the sessions was at hand, and it
// sounded at his desk with him away (Knock.js). One held is said in the
// journal with why, once for a burst as a knock is, and spends no
// sound's burst. The notices daemon says no chime for one it holds by
// held notices, so that line is said only of an urgent message.
//
// A knock that sounds is told to the notices daemon with the notices it
// was for, which is how that keeps a conversation to one knock while its
// letter lies unread (modules/notices' daemon.rs). Sounded is that its
// player was started with no call heard on this machine (CallHeard.qml):
// in the two seconds before a call is heard to begin, a knock the calls
// program swallows is still told.
import qs
import Quickshell
import QtQuick
import KeyTimes
import "Knock.js" as Knock
import "SessionLines.js" as SessionLines

Singleton {
    id: root

    // When the last burst of each kind began (Knock.js's kind), as
    // `clock` said it: none of a kind that never was.
    property var last: ({})

    // The moment a knock is made at, in milliseconds on two clocks, but
    // for a case that says its own: `ran`, the shell's monotonic clock,
    // which nothing sets but which stands still while the machine
    // sleeps, and `wall`, the wall's, which a sleep moves on but which
    // is set, back as well as on. A burst is what both call one
    // (Knock.js's begins). By the wall's alone a stamp left ahead of it
    // took his safe word's sound, with no line, when the clock came
    // round to it again; by the running clock alone a sleep begun
    // inside two seconds of a knock left what was left of them to run
    // after the wake (councils, 2026-12-12). Two silences are left: a
    // sleep the wall's clock was set back across by its length, to
    // within two seconds, and a wake at which the kernel moved the
    // wall's clock on by nothing, on a machine with nothing to time
    // its sleep by. And the wall's clock stepped inside a burst knocks
    // a second time, the knock being the side to fail on.
    property var clock: () => ({ ran: KeyTimes.now(), wall: Date.now() })

    // The moment by `clock`, or none where its read throws or answers
    // no time on either clock, each said in the journal: none knocks
    // (Knock.js's begins). Each clock's time is read once, inside the
    // guard, and kept as read: judged and then read again from what
    // the clock answered, a time that changed between, or threw at
    // its second read, was outside it (a council, 2026-12-12). Thrown
    // out of the knock it left no sound and no line of the knock's
    // own, and what the notice does after its knock undone (a
    // council, 2026-12-12). It guards a clock to come:
    // on a desktop today the notices' line is read on the plugin's
    // clock before it reaches here (Daemon.qml's said), so a throw
    // there stops the notice before its knock, and nothing a desktop
    // runs answers no time.
    function moment() {
        let now;
        try {
            const read = root.clock();
            now = { ran: read?.ran, wall: read?.wall };
        } catch (error) {
            console.warn(Knock.unread(error));
            return undefined;
        }
        if (Knock.timed(now))
            return now;
        console.warn(Knock.timeless(now));
        return undefined;
    }

    // The want bell's word for `sound` now. Asked only as a knock is due
    // (chime), so a shell that shows notices alone reads nothing of the
    // sessions until one is.
    function held(sound) {
        return SessionLines.wantBell(sound, Quiet.on, Sessions.markedAway,
            SessionLines.shellSays(Sessions.behindTheLock, Sessions.stillAnHour));
    }

    // `ids` are the notices that chime, none where none does, which the
    // journal's line names: whether one chimes is read from them, so the
    // line never names a notice the knock wasn't for, nor none.
    function chime(alarms, ids) {
        const sound = Options.sounds.addressed ?? "";
        if (!Knock.due({ chimes: ids.length > 0, alarms: alarms, sound: sound }))
            return;
        const became = Knock.knock(alarms, held(sound));
        const kind = Knock.kind(alarms, became);
        const now = root.moment();
        if (!Knock.free(now, kind, root.last))
            return;
        // A knock with no moment leaves the burst that stood: stamped
        // with none, one failed read wiped it, and the good read behind
        // it knocked a third time (a council, 2026-12-12). It begins
        // none either, so with no burst standing the message behind it
        // knocks too, and a clock that is never read knocks every
        // message, each behind its line, with no bound: the knock is
        // the side to fail on, and a knock held is held all the same.
        if (now !== undefined)
            root.last = Object.assign({}, root.last, { [kind]: now });
        const played = 'exec "$2" --volume=0.4 "$3"';
        if (became === "knocked")
            Niri.spawn(["sh", "-c", alarms ? played : `"$1" || ${played}`, "chime",
                Options.sounds.calls, Options.sounds.player, sound]);
        // His safe word's marks no conversation, and one a hold took
        // made no sound: told of either, the daemon kept quiet a run
        // of messages he never heard.
        if (became === "knocked" && !alarms && !CallHeard.on)
            Notices.knocked(ids);
        console.info(Knock.said(became, alarms, SessionLines.heldSince(became), ids));
    }
}
