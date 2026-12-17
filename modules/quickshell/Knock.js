// What becomes of a notice's knock (Knocks.qml's chime), worked out apart
// from the sound so tests/notice-line.qml holds it in Qt's own engine, as
// the arrival line's own choosing is. Whether a call is heard on this
// machine is told it (CallHeard.qml, by Knocks.qml): a knock made in one
// is held by the call, and one is made as the call ends for what came in
// it and still lies unread.
.pragma library

// The least time between two knocks, so a burst knocks once.
const APART = 2000;

// Whatever breaks a line, or pads one, in why a clock went unread.
const SPACES = /\s+/g;

// The most of why a clock went unread that a line says, in characters:
// what is thrown is as long as a clock to come makes it (a council,
// 2026-12-12).
const WHY_MOST = 120;

// Whether a notice is due a knock: only one the notices daemon says
// chimes, which needs Joel, a message to him or a meeting he's in with
// others starting, or alarms, someone stopping his agents with his safe
// word; and only with a sound set. Asked apart from
// what holds one, so what holds it is read only for one that is due.
function due({ chimes, alarms, sound }) {
    return (chimes || alarms) && sound !== "";
}

// What a notice just heard asks of the knock, `now` being the notice as
// the history has it, `was` what it was when last heard, none for one
// new to the shell, and `came` whether it's first heard open after the
// daemon's first whole answer, so it came while the shell was hearing.
// One that came knocks where the daemon says it chimes or alarms. One
// `raised` since it was last heard knocks where it chimes, as a meeting
// said in place does when it starts, and never as the shell first hears
// it, so a restart raises none and knocks for none. It lived in
// Notices.qml's took, where no check ran it (councils, 2026-12-15 and
// 2026-12-16).
function heard(was, now, came) {
    const raised = Boolean(was && now.raisedAt && now.raisedAt !== was.raisedAt);
    return {
        raised,
        chimes: (came || raised) && Boolean(now.chimes),
        alarms: came && Boolean(now.alarms)
    };
}

// The kind a knock is, by which its burst is kept, `became` being what
// became of it (knock): his safe word's, one that sounds, or one held.
// Kept as one, a knock held stamped the time every knock was held to,
// so his safe word inside two seconds of a message held made no sound
// and no line, and neither did a message once the hold lifted (a
// council, 2026-12-12). His safe word is held to its own burst alone,
// since it can't wait on a message's. A message heard with his safe
// word is his safe word's knock: the one sound tells him, and where the
// message's own was held no line says so.
function kind(alarms, became) {
    if (alarms) {
        return "alarm";
    }
    return became === "knocked" ? "knock" : "held";
}

// Whether `now` is inside the two seconds after `last`, both on one
// clock. A time that is no finite number is inside nothing: nothing, an
// empty word and a no read as nought where they were only compared, and
// so as inside a burst that began at nought (a council, 2026-12-12).
function inside(now, last) {
    return Number.isFinite(now) && Number.isFinite(last) && now >= last && now - last < APART;
}

// Whether a knock at `now` begins a burst, `last` being when the burst
// before it of its kind began, none for never, each a moment on two
// clocks (Knocks.qml's clock): `ran`, the shell's running clock, and
// `wall`, the wall's. A burst is what both call one. The running clock
// stands still while the machine sleeps, so by it alone a knock up to
// two seconds after a wake made no sound and no line; the wall's is
// set, back as well as on, so by it alone a stamp left ahead held
// every knock of the kind, his safe word's too, until the clock came
// round again (councils, 2026-12-12). It is written as what a burst is
// not, so whatever is no burst knocks: a sleep, either clock gone back,
// a running clock stood still past two of the wall's seconds, and a
// time that is no number. Never is none said, and not nought, which is
// a time like any other on a clock that counts from when the machine
// came up.
function begins(now, last) {
    if (last === undefined || last === null) {
        return true;
    }
    return !(inside(now?.ran, last.ran) && inside(now?.wall, last.wall));
}

// Whether a knock of the kind `sort` at `now` begins a burst, `last`
// being when the burst before it of each kind began (Knocks.qml's
// last), each a moment on both clocks. A message that sounds is held
// to his safe word's burst as well as its own: the line that stopped
// his agents and the stop's own notice come together, and behind his
// safe word's knock the message made a second, or none, by whether
// the two were heard as one (a council, 2026-12-12). His safe word is
// held to its own alone, and so is a knock held, whose burst is of
// its line.
function free(now, sort, last) {
    const bursts = sort === "knock" ? ["knock", "alarm"] : [sort];
    return bursts.every(one => begins(now, last[one]));
}

// `words` on one line: each control character a space, and each run of
// spaces one. The check's own reader of the journal stops at a control
// character, so one left in was a line read shorter than it was said.
function plain(words) {
    const shown = words
        .split("")
        .map(one => (one < " " || (one >= "\u007f" && one <= "\u009f") ? " " : one));
    return shown.join("").replace(SPACES, " ").trim();
}

// `words` cut at `WHY_MOST` characters, saying so, and one short of
// that where the cut would fall inside a character written as two.
function cut(words) {
    if (words.length <= WHY_MOST) {
        return words;
    }
    const last = words.charCodeAt(WHY_MOST - 1);
    const most = last >= 0xd800 && last <= 0xdbff ? WHY_MOST - 1 : WHY_MOST;
    return `${words.slice(0, most)} (cut at ${WHY_MOST} characters)`;
}

// Why a read of the knock's clock threw `error`, on one line: its
// message, else the thing itself as a word, else that nothing says.
// Anything may be thrown, nothing among it, and a thing with no words
// throws in its turn as it is made one: read bare, either threw out of
// the knock the line was for (a council, 2026-12-12). A nought, a no
// and a no-number are things with a word, and were said as nothing
// where whatever read as no was passed over. The whole is cut at
// `WHY_MOST` characters, and says so (a later council, that day).
function why(error) {
    try {
        const words = plain(String((error?.message || undefined) ?? error ?? ""));
        return cut(words) || "nothing says why";
    } catch (_wordless) {
        return "nothing says why";
    }
}

// The journal's line for a knock whose clock went unread, `reason`
// being why. It says what the knock is taken as and not that it
// sounds: a knock held makes no sound, and the line stood above the
// one saying it was held (a council, 2026-12-12). It said "a burst's
// first", which is true of whether it knocks and not of what follows:
// with no moment to keep it begins no burst, so with none standing
// the next knocks too (a later council, that day).
function untimed(reason) {
    const taken = "so this knock is inside no burst and begins none";
    return `notices: couldn't read the knock's clock (${reason}), ${taken}`;
}

// What the journal says where the read of the knock's clock threw
// `error` (Knocks.qml's moment).
function unread(error) {
    return untimed(why(error));
}

// Whether `moment` is one: a number on both clocks. One that isn't is
// inside no burst, so it knocks, and with no line for it five messages
// sent together read in the journal as five bursts (a council,
// 2026-12-12).
function timed(moment) {
    return Number.isFinite(moment?.ran) && Number.isFinite(moment?.wall);
}

// What the journal says where the clock answered `moment` and it is no
// such moment, naming the clock that gave no time where the other
// gave one: said the same of both, a line told nobody which half to
// look at (a council, 2026-12-12).
function timeless(moment) {
    const ran = Number.isFinite(moment?.ran);
    const wall = Number.isFinite(moment?.wall);
    if (ran === wall) {
        return untimed("it answered no time");
    }
    return untimed(`its ${ran ? "wall" : "running"} clock answered no time`);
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
// moment the daemon and the shell disagree. While a call is heard on
// this machine (`calling`) it is "called", held by the call whatever
// else holds it, as a card is (Joel, 2026-12-15: "silence the bell in
// calls for sure"): the shell holds it itself, where it asked the calls
// program and never knew whether its sound was made, so what came in a
// call can be knocked for once as the call ends (Knocks.qml).
function knock(alarms, held, calling) {
    if (alarms) {
        return "knocked";
    }
    if (calling) {
        return "called";
    }
    return held === "rung" ? "knocked" : held;
}

// What waits for a call's end with `ids` and `needing` come in it:
// `waited`, then each of them it lacks, once, those that chimed ahead of
// those of his kind needs that came with them. The second are waited
// for though none chimes: the notices daemon says no chime for a
// conversation it knocked for while its letter lies unread, so the
// lines behind a first one a call held would be knocked for by nothing.
function waitedWith(waited, ids, needing) {
    const more = ids.concat(needing)
        .filter((id, at, all) => !waited.includes(id) && all.indexOf(id) === at);
    return waited.concat(more);
}

// Those of `ids`, the notices a call held the knock of, that the shell
// still holds unread as it ends, `made` being its notices by number: one
// he read in the call, or that left, is knocked for no more.
function stillUnread(ids, made) {
    return ids.filter(id => made[id] !== undefined && made[id].read !== true);
}

// The journal's line for what became of a knock (`became`, knock's word),
// `since` being why one was held, in the words the bell's own line says
// it (SessionLines.js's heldSince). One held is said: with no line, a
// knock that failed read the same as one held on purpose. It said "a
// message to Joel" of every knock, a meeting's too, so a knock at a
// meeting's start read as a message that never came (a council,
// 2026-12-16). It says which notices it was for, `ids`, by their
// numbers and no word of theirs, so a knock is counted by what it was
// for against each notice's own record.
// His safe word's line names none and reads none, so it is said
// whatever came with it.
function said(became, alarms, since, ids) {
    if (became === "knocked" && alarms) {
        return "notices: knocked for Joel's safe word";
    }
    const those = ids.length === 1 ? `notice ${ids[0]}, which needs Joel`
        : `notices ${ids.join(", ")}, which need Joel`;
    return became === "knocked" ? `notices: knocked for ${those}`
        : `notices: held the knock for ${those}, ${since}`;
}
