// What the arrival line says (NoticeLine.qml): which notice it shows,
// whether it's up, and how many more wait, worked out apart from the
// surface so tests/notice-line.qml can hold it in Qt's own engine. It
// orders nothing: the notices daemon serves which one is in front, the
// first critical one and how many wait (modules/notices' front.rs), since
// the daemons are the data layer (Joel, 2026-11-12), and the line only
// picks between the two by what the shell alone knows, and in a call
// takes the first in the daemon's own order that shows through one.
.pragma library

// Whether a call is on, by what the account's calls-heard file last said
// (modules/calls' heard.rs writes "on" or "off" there, and again every
// two seconds) and whether it's gone `stale`, unwritten for longer than
// a few of those. Only an "on" written lately is a call: a file its
// keeper stopped writing can't say one is still on, and read as one it
// would hold his notices for good.
function calling(said, stale) {
    return !stale && said.trim() === "on";
}

// Whether a notice shows through a call rather than waiting for its end
// (Joel, 2026-12-15: "silence the bell in calls for sure", and a card
// drew over his call the day after), `made` being the notice as the
// history has it and `hints` what its sender said of it: a critical one,
// which needs him now; his safe word, someone stopping his agents; and
// the calendar's telling that a meeting he's in with others has begun,
// which held to the call's end would tell of a start already missed. The
// daemon says which chime (modules/notices' judged.rs), and the
// meeting's own hint tells its start from a message to him, which waits.
function through(made, hints) {
    if (!made) {
        return false;
    }
    return made.urgency === "critical" || made.alarms === true
        || (made.chimes === true && hints?.["x-meeting-begun"] === true);
}

// The notice the line shows, by id, or -1: the one in front, or while
// notices are held (Quiet.qml) only the first critical one, as only a
// critical card shows then. One read or withdrawn leaves the front at
// once, since it no longer asks anything of him (Joel, 2026-11-12: what's
// no longer applicable should disappear).
//
// In a call (`inCall`) that isn't held as well, it's the first in the
// daemon's order that `stands` through one, given its id, whoever is in
// front: the rest stay open and unshown, their time not running, and the
// line takes them up in that order once the call is over.
function chosen(front, held, inCall = false, stands = () => false) {
    if (inCall && !held) {
        const first = (front?.order ?? []).find(one => stands(one));
        return typeof first === "number" ? first : -1;
    }
    const id = held ? front?.critical : front?.id;
    return typeof id === "number" ? id : -1;
}

// His four kinds as the notices daemon says them (modules/notices'
// judged.rs), and the word for one it says no kind of.
const KINDS = ["needs", "important", "interest", "none"];
const UNSAID = "unsaid";

// What the shell says as a call ends of the notices it left waiting
// through it, `kinds` being the kind the daemon said of each, or none:
// how many, and how many of each kind, so a week's journal tells how
// many cards a call holds and whether drawing each for its full time
// after it is too long a tail (VV0WMB, 2026-12-16).
function heldSaid(kinds) {
    const named = kinds.map(kind => KINDS.includes(kind) ? kind : UNSAID);
    const counted = KINDS.concat([UNSAID])
        .map(kind => ({ kind, many: named.filter(one => one === kind).length }))
        .filter(one => one.many > 0)
        .map(one => `${one.kind} ${one.many}`);
    const by = counted.length > 0 ? ` (${counted.join(", ")})` : "";
    return `held through the call: ${kinds.length}${by}`;
}

// Whether the line is up with a notice chosen. It steps aside while the
// notices are gathered where the launcher's keys reach them, so each is in
// one place; and under the talk line, which sits in the same place, only a
// critical one shows, since he's saying something.
function up(chosenId, gathered, talking, critical) {
    if (chosenId < 0 || gathered) {
        return false;
    }
    return !talking || critical;
}

// What the line shows: "notice", "playing" or nothing. What's playing
// shows for its moment (Music.qml's arrival) over a notice that can wait,
// since a media key Joel just pressed put it there, but never over a
// critical one, nor where the notice would step aside: in the launcher's
// notices or under the talk line.
function shows({ noticeUp, critical, playing, gathered, talking }) {
    if (noticeUp && critical) {
        return "notice";
    }
    if (playing && !gathered && !talking) {
        return "playing";
    }
    return noticeUp ? "notice" : "";
}

// Plain text as styled text, which a notice's words are, so what's playing
// can stand where they do with an artist's name read as written.
function escaped(text) {
    return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

// How long a notice stays on the line before it rests, in milliseconds:
// what its sender asked, or five seconds, ten for one offering something
// to do. Quickshell's documents call the sender's timeout seconds, but it
// passes on what the sender said, which is milliseconds.
function lasts(expireTimeout, actions) {
    if (expireTimeout > 0) {
        return expireTimeout;
    }
    return actions > 0 ? 10000 : 5000;
}

// The resting notices to close, by id, so no more than `most` of those
// that may be closed rest, the oldest first, each of `resting` saying
// its `id`, when it came (`at`), and whether it's `critical`, `read` and
// a piece's own `arrival`. A critical one unread is never closed for
// another: with a card it stayed up, and it waits on him either way;
// read, it's as any other, or they'd rest without end. Nor is a piece's
// own, which its piece takes back by itself (Arrivals.qml) and could no
// longer once closed, leaving what it said unread for good.
function spared(resting, most) {
    const closable = resting.filter(one => !(one.critical && !one.read) && !one.arrival)
        .sort((a, b) => a.at - b.at);
    return closable.slice(0, Math.max(0, closable.length - most)).map(one => one.id);
}

// How many others wait behind the one shown, which the line counts at its
// far end, and Super+N reaches them all: every one waiting, the one shown
// aside.
function more(front, chosenId) {
    const waiting = front?.waiting ?? 0;
    return Math.max(0, chosenId < 0 ? waiting : waiting - 1);
}
