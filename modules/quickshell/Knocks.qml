pragma Singleton
// The knock for a message to Joel himself. One the notices daemon says
// chimes as its card shows knocks once, softly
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
import qs
import Quickshell
import QtQuick
import KeyTimes
import "Knock.js" as Knock
import "SessionLines.js" as SessionLines

Singleton {
    id: root

    // When the last burst of each kind began (Knock.js's kind), in
    // milliseconds on `clock`: none of a kind that never was.
    property var last: ({})

    // The time a knock is made at: the shell's monotonic clock, which
    // nothing sets, but for a case that says its own. On the wall's
    // clock a burst was told by a time that is set, back as well as on:
    // a stamp left ahead of it took his safe word's sound, with no
    // line, when the clock came round to it again (a council,
    // 2026-12-12). This one stands still while the machine sleeps, so a
    // sleep begun inside two seconds of a knock leaves what was left of
    // them to run after the wake.
    property var clock: () => KeyTimes.now()

    // The want bell's word for `sound` now. Asked only as a knock is due
    // (chime), so a shell that shows notices alone reads nothing of the
    // sessions until one is.
    function held(sound) {
        return SessionLines.wantBell(sound, Quiet.on, Sessions.markedAway,
            SessionLines.shellSays(Sessions.behindTheLock, Sessions.stillAnHour));
    }

    function chime(chimes, alarms) {
        const sound = Options.sounds.addressed ?? "";
        if (!Knock.due({ chimes: chimes, alarms: alarms, sound: sound }))
            return;
        const became = Knock.knock(alarms, held(sound));
        const kind = Knock.kind(alarms, became);
        const now = root.clock();
        if (!Knock.free(now, kind, root.last))
            return;
        root.last = Object.assign({}, root.last, { [kind]: now });
        const played = 'exec "$2" --volume=0.4 "$3"';
        if (became === "knocked")
            Niri.spawn(["sh", "-c", alarms ? played : `"$1" || ${played}`, "chime",
                Options.sounds.calls, Options.sounds.player, sound]);
        console.info(Knock.said(became, alarms, SessionLines.heldSince(became)));
    }
}
