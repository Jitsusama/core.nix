// What the shell says of Joel's keys and pointer, still or in use, as
// Still.qml keeps it and writes it for what outside the shell asks. One
// of two words: "still" with `since`, his last key or pointer, said once
// ten minutes have passed with none; or "here" with `since`, his first
// key or pointer after such a stillness, and `stillFrom`, when that
// stillness began. Each time is in milliseconds since 1970, and a shell
// that has seen no stillness yet says "here" with both 0.
//
// These are plain functions of what they are given, so the
// `the-shell-says-how-long-his-keys-were-still` check holds them to
// their cases (modules/quickshell/tests/stillness.qml).
.pragma library

const TEN_MINUTES = 600000;
const HOUR = 3600000;

// What a shell says before it has seen any stillness.
function unseen() {
    return { word: "here", since: 0, stillFrom: 0 };
}

// Whether a time is one the file may hold: a whole count of milliseconds.
function counted(time) {
    return Number.isSafeInteger(time) && time >= 0;
}

// What a line of the file says, or null where it says neither word with
// its times: a file never written, cut short, or of another shape, which
// a shell starting takes as no word kept. The line's `said` is for its
// readers outside the shell and is left out here.
function read(text) {
    let kept = null;
    try {
        kept = JSON.parse(text);
    } catch (_cut) {
        return null;
    }
    if (kept?.word === "still" && counted(kept.since) && kept.since > 0) {
        return { word: "still", since: kept.since, stillFrom: 0 };
    }
    if (kept?.word === "here" && counted(kept.since) && counted(kept.still_from)) {
        return { word: "here", since: kept.since, stillFrom: kept.still_from };
    }
    return null;
}

// The file's one line for a word, with when it is said and whether the
// lock is asked for or up as it is: the word and its times and nothing of
// what he typed or where. Keys at a locked screen are a password being
// typed, by him or not, so a reader weighs a "here" said locked by that.
function line(state, said, locked) {
    const told = state.word === "still"
        ? { word: "still", since: state.since, said, locked: locked === true }
        : { word: "here", since: state.since, still_from: state.stillFrom, said,
            locked: locked === true };
    return `${JSON.stringify(told)}\n`;
}

// Ten minutes have passed with no key or pointer, as heard at `now`: his
// keys are still since ten minutes before. A stillness already said keeps
// its own beginning, as one carried over a restart of the shell does.
function went(state, now) {
    if (state.word === "still") {
        return state;
    }
    return { word: "still", since: now - TEN_MINUTES, stillFrom: 0 };
}

// A key or the pointer at `now`: after a stillness he is here from then,
// and the stillness it ended is kept beside it. With none said, nothing
// changes, since a pause under ten minutes was never a stillness.
function came(state, now) {
    if (state.word !== "still") {
        return state;
    }
    return { word: "here", since: now, stillFrom: state.since };
}

// Whether his keys have been still an hour at `now`, the stillness he
// named as away (2026-12-11: "any time i do not interface with the
// computer for an hour").
function hourGone(state, now) {
    return state.word === "still" && now - state.since >= HOUR;
}
