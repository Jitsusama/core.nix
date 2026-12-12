// What becomes of a notice's knock (Knocks.qml's chime), worked out apart
// from the sound so tests/notice-line.qml holds it in Qt's own engine, as
// the arrival line's own choosing is. A call being on is the one thing it
// can't know here: Knocks.qml asks the calls program first, but for an
// alarm, and the sound plays only when it says none is on.
.pragma library

// The least time between two knocks, so a burst knocks once.
const APART = 2000;

// Whether a notice is due a knock: only one the notices daemon says
// chimes, a message to Joel himself, or alarms, someone stopping his
// agents with his safe word; and only with a sound set. Asked apart from
// what holds one, so what holds it is read only for one that is due.
function due({ chimes, alarms, sound }) {
    return (chimes || alarms) && sound !== "";
}

// The kind a knock is, by which its burst is kept, `became` being what
// became of it (knock): his safe word's, one that sounds, or one held.
// Kept as one, a knock held stamped the time every knock was held to,
// so his safe word inside two seconds of a message held made no sound
// and no line, and neither did a message once the hold lifted (a
// council, 2026-12-12). His safe word is held to its own burst alone,
// since it can't wait on a message's.
function kind(alarms, became) {
    if (alarms) {
        return "alarm";
    }
    return became === "knocked" ? "knock" : "held";
}

// Whether a knock at `now` begins a burst, `last` being when the burst
// before it of its kind began, none for never.
function begins(now, last) {
    return now - (last ?? 0) >= APART;
}

// What becomes of a knock that is due: "knocked" where it sounds, else
// the word for what holds it. `held` is the want bell's word for a sound
// now (SessionLines.js's wantBell): "rung" where one is free to sound,
// else what holds it, which is held notices (Quiet.qml: Do Not Disturb,
// or the screen shared), his away mark, his locked screen or his keys an
// hour still. Held notices alone held it before, and it sounded in an
// empty room while the bell beside it was held, five times inside five
// minutes on a morning he was away (his desktop's journal, 2026-12-12),
// against his "under any of those we should be silent" (2026-12-11). One
// held is never knocked later, as a bell held isn't: its card still
// stands. An alarm knocks whatever holds, since it can't wait. Held
// notices seldom reach here as a hold: the notices daemon says no chime
// for one it holds by them, so that word is for an urgent message, or a
// moment the daemon and the shell disagree.
function knock(alarms, held) {
    return alarms || held === "rung" ? "knocked" : held;
}

// The journal's line for what became of a knock (`became`, knock's word),
// `since` being why one was held, in the words the bell's own line says
// it (SessionLines.js's heldSince). One held is said: with no line, a
// knock that failed read the same as one held on purpose.
function said(became, alarms, since) {
    if (became !== "knocked") {
        return `notices: held the knock for a message to Joel, ${since}`;
    }
    return alarms ? "notices: knocked for Joel's safe word"
        : "notices: knocked for a message to Joel";
}
