// What the shell says of Joel's keys and pointer, still or in use, as
// Still.qml keeps it and writes it for what outside the shell asks. One
// of two words: "still" with `since`, his last key or pointer, said once
// ten minutes have passed with none; or "here" with `since`, his first
// key or pointer after such a stillness, and `stillFrom`, when that
// stillness began. Each time is in milliseconds since 1970, and a shell
// that has seen no stillness yet says "here" with both 0.
//
// A key at a locked screen is a password being typed, by him or not, so
// it moves neither the word nor its times: a stillness lasts through it,
// and ten minutes under a lock are a stillness from the lock's asking
// whatever was pressed at it meanwhile. He's said here again by the lock
// let go with keys in use, as his password's last key is, or by his first
// key after it. Said from the lock's word as the line was written and no
// more, a key at the lock ended his stillness for every reader, and ten
// minutes on the line read still from that key, when he left on no line
// (a council, 2026-12-11).
//
// Still.qml keeps the word with what else decides the next (`begun`):
// whether a look is owed, when the lock was asked for, and whether a key
// at it was said. Each thing heard gives those anew, with the journal's
// words for it or "" where it says nothing.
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
// lock is asked for or up as it is: the word, its times and the lock's
// word, and no key he typed nor the window it went to. The lock's word is
// the lock as the line is said and nothing of the key in `since`, which a
// key at a locked screen never moves (`keyed`).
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

// What a shell keeps as it starts: the word, whether the shell before said
// his keys still and this one's first second hasn't yet said whether they
// still are (`owed`), when the lock was asked for, 0 while there's none
// (`asked`), and whether a key at this lock was said (`pressed`).
function begun(state, owed) {
    return { state, owed: owed === true, asked: 0, pressed: false };
}

// What is kept with one thing changed.
function given(all, changed) {
    return Object.assign({}, all, changed);
}

// He's at the machine at `now`, said so with `said` where it ends a
// stillness or a look owed, and with nothing where neither stood.
function arrived(all, now, said) {
    if (!all.owed && all.state.word !== "still") {
        return { all, said: "" };
    }
    return { all: given(all, { state: came(all.state, now), owed: false }), said };
}

// A key or the pointer at `now`. At a locked screen it changes nothing,
// and the first at each lock is said, so the journal holds that someone
// pressed one there.
function keyed(all, now) {
    if (all.asked === 0) {
        return arrived(all, now, "a key, so Joel is at the machine again");
    }
    if (all.pressed) {
        return { all, said: "" };
    }
    return { all: given(all, { pressed: true }),
        said: "a key at the locked screen, which ends no stillness" };
}

// Who's marked at the machine, heard where a look was owed: the shell
// before said his keys still, and this one's first second passed with no
// key. Someone marked says him here from `now`, unless the screen is
// locked, where the mark is anyone's key at it.
function marked(all, there, now) {
    if (!all.owed) {
        return { all, said: "" };
    }
    const before = "the shell before said his keys still";
    if (!there) {
        return { all: given(all, { owed: false }),
            said: `${before} and nobody is marked at the machine, so they're still from when`
                + " it said" };
    }
    if (all.asked > 0) {
        return { all: given(all, { owed: false }),
            said: `${before}, and whoever is marked at the machine is at a locked screen, so`
                + " they're still from when it said" };
    }
    return arrived(all, now,
        `${before}, but someone is marked at the machine, so he's here`);
}

// The lock is asked for at `now`.
function locking(all, now) {
    return { all: given(all, { asked: now, pressed: false }), said: "" };
}

// The lock is let go at `now`. With keys in use as it goes (`inUse`), as
// his password's last key is, he's here from then; let go by a program
// with none, his next key says so.
function lettingGo(all, inUse, now) {
    const free = given(all, { asked: 0, pressed: false });
    return inUse
        ? arrived(free, now, "the lock let go with keys in use, so Joel is at the machine again")
        : { all: free, said: "" };
}

// Ten minutes have passed since the lock was asked for, and it stands:
// his keys are still from its asking, whatever was pressed at it since,
// where no stillness was said already. With no key at it the ten still
// minutes say the same from his last key, a little before (`stilledTen`).
function lockedLong(all) {
    if (all.asked === 0 || all.state.word === "still") {
        return { all, said: "" };
    }
    return { all: given(all, { state: { word: "still", since: all.asked, stillFrom: 0 } }),
        said: "ten minutes under the lock, so his keys are still from when it was asked for" };
}

// Ten minutes have passed with no key or pointer, as heard at `now`.
function stilledTen(all, now) {
    return { all: given(all, { state: went(all.state, now) }), said: "" };
}

// Whether his keys have been still an hour at `now`, the stillness he
// named as away (2026-12-11: "any time i do not interface with the
// computer for an hour").
function hourGone(state, now) {
    return state.word === "still" && now - state.since >= HOUR;
}
