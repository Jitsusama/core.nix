// An ask Joel answered by a line typed to its session, whose session runs nothing:
// parked, paused or out of reach. A line typed to an asking session ends no ask. Its
// session marks the want as written to (`writtenTo`, when his line came), on a
// question and on a run that ended blocked, and the run that line starts settles
// it. The agents daemon keeps that mark as last heard where the session parks, is
// paused or goes unheard (its wants/kept/unrun.rs), so an ask he answered never
// stands again as one he has not: a yes of his is asked for once (Joel, 2026-12-18),
// and that nobody runs the answer is cured by a wake of that session, never by the
// row asking him again (DM2UB0's ruling, the same day). What the shell does with
// the mark there is said here once, so For You's row and count (Now.qml's
// forYouItems, unheardRow and wantRow) and Super+N's pile (LetterPile.qml's left)
// can't part, and tests/letters.qml holds it in Qt's own engine. Each is judged by
// the record's fields, never by what any row says.
.pragma library

// The word, of For You's own (`on:waiting`), that says each way such a session
// stands.
const WORDS = {
    parked: "answeredParked",
    paused: "answeredPaused",
    unreached: "answeredUnreached",
    waking: "answeredWaking"
};

// When the line of his came that `thing` says he wrote to it, in milliseconds,
// or NaN where it says none or one that is no time.
function came(thing) {
    return typeof thing?.writtenTo === "string" ? Date.parse(thing.writtenTo) : Number.NaN;
}

// How the session a kept `record` was made of stands, as the daemon's record
// says it: `beyondReach` where its machine is out of reach past its ride
// (Sessions.qml's unheardAsks), `parked` true or false only where a presence
// names it held for its wake, parked or on its way back (wants/kept.rs), and
// else nothing, a session nothing hears, which to him is out of reach.
function keptAs(record) {
    if (record?.beyondReach === true) {
        return "unreached";
    }
    if (record?.parked === true) {
        return "parked";
    }
    return record?.parked === false ? "waking" : "unreached";
}

// An ask the daemon keeps while its session is unheard (`record`, Sessions.qml's
// unheardAsks) that he answered by a line: `{ at, how }`, when his line came and
// how its session stands, or null where it still needs him. It does where its
// first says no such time, and where anything it asks beside that (`also`, each
// his to answer) says none: only the first has a row while its session is
// unheard, so a thing beside it unwritten to is asked through that row, as the
// daemon counts its cell as needing him.
function unheard(record) {
    const at = came(record);
    const beside = Array.isArray(record?.also) ? record.also : [];
    const whole = Number.isFinite(at) && beside.every(one => Number.isFinite(came(one)));
    return whole ? { at, how: keptAs(record) } : null;
}

// What a heard session asks first (`want`, as the daemon serves it) that he
// answered by a line, where that session runs nothing: `{ at, how }`, or null
// where it says no such time or its session runs, whose reply is awaited. Its
// `presence` says it paused, and one that parked while paused (`paused` beside
// its parked state) is still paused, as the daemon rules it (standing.rs);
// `parked` says the shell lists it among those parked. What it asks beside its
// first is a row of its own, and never read here.
function heard(want, presence, parked) {
    const at = came(want);
    const rests = parked === true || presence?.state === "parked";
    let how = "";
    if (presence?.state === "paused" || (rests && presence?.paused === true)) {
        how = "paused";
    } else if (rests) {
        how = "parked";
    }
    return Number.isFinite(at) && how !== "" ? { at, how } : null;
}

// What its row says at its side of an ask so answered (`stood`, unheard's or
// heard's): that he answered, when, as `clock` says a moment, and how its
// session stands, in For You's `words`; "" for one that still needs him.
function said(stood, words, clock) {
    return stood === null ? ""
        : String(words?.[WORDS[stood.how]] ?? "").replace("{clock}", () => String(clock(stood.at)));
}
