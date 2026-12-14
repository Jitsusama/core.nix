// What the shell says of Joel's keys and pointer, still or in use, as
// Still.qml keeps it and writes it for what outside the shell asks. One
// of two words: "still" with `since`, his last key or pointer, said once
// ten minutes have passed with none; or "here" with `since`, his first
// key or pointer after such a stillness, and `stillFrom`, when that
// stillness began. Each time is in milliseconds since 1970. A shell that
// found no line from one before says "here" from its own start, with no
// stillness beside it: the first of a session starts as he logs in, and
// said since no time at all, nothing that asks since when he's been back
// could read it (`started`).
//
// A machine asleep hears no key and says no line, so the ten minutes
// are never heard to pass: a lid closed inside them left him read as
// here from before it, through the night and the next day's keys. The
// line is said each minute, so ten or more since its last saying are
// taken as a sleep, and his keys as still from then (`slept`). A clock
// set on leaves the same gap with him at his keys, and reads the same
// until a key that follows a second's rest: whether his keys are in
// use is known only from before the gap, where a lid closed on his
// last touch leaves them read as in use with nobody there, so it says
// nothing of who is there after it: the shell forgets it at a gap, and
// a lock let go as the first thing heard after one says nobody here
// (`letGo`). A stillness is also what his keys must follow to take a
// mark that he's away off (pieces/AwayKeys.js), so a clock set on
// gives them one with nobody having left.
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

// What a shell holds before it has read what the one before it kept.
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

// What a shell starts from at `now`: the word the one before it kept
// (`was`, `read`'s answer), owing a look where that was still; or, with
// none kept, him here from this start, said for the journal.
function started(was, now) {
    if (was) {
        return { all: begun(was, was.word === "still"), said: "" };
    }
    return { all: begun({ word: "here", since: now, stillFrom: 0 }, false),
        said: "no line was kept by a shell before, so Joel is here from this start" };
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

// Whether the line, last said at `last`, went unsaid ten minutes or
// more by `now`: a shell that didn't run, as on a machine asleep. A
// line never said and a clock that went back are none.
function gapped(last, now) {
    return last > 0 && now - last >= TEN_MINUTES;
}

// The line was last said at `last`, and something is heard at `now`. Ten
// minutes or more between them are a shell that didn't run, as on a
// machine asleep: his keys are still from that last saying, or from the
// lock's asking where one stands, as ten minutes under it are. A line
// never said, a clock that went back and a stillness already said give
// nothing. A clock set ten minutes on reads as a sleep too, and his next
// key says him here.
function slept(all, last, now) {
    if (!gapped(last, now) || all.state.word === "still") {
        return { all, said: "" };
    }
    const locked = all.asked > 0;
    const since = locked ? all.asked : last;
    const from = locked ? "the lock was asked for" : "it was last said";
    return { all: given(all, { state: { word: "still", since, stillFrom: 0 } }),
        said: "the line went unsaid ten minutes or more, as a machine asleep leaves it, so his"
            + ` keys are still from when ${from}` };
}

// Everything the shell hears, in the order it is taken: what the time
// since the line's last saying, `last`, makes of what is kept (`slept`),
// then what the thing heard gives of that (`what`, one of the functions
// here, given what is kept, the time, and whether the line had gone
// unsaid, `gapped`). It stands here, where a case reaches it: weighed in
// the shell, the order was held for the minute's saying and the lock
// alone, and a key weighed before the sleep found him here from before
// the lid closed and changed nothing (a council, 2026-12-13). The
// second is worked out from what the first gives before either is
// taken, so the two hold only for a shell that hears nothing between
// taking them, as one that takes both in a single turn does.
function heard(all, last, now, what) {
    const woke = slept(all, last, now);
    return [woke, what(woke.all, now, gapped(last, now))];
}

// The lock let go, as `heard` is given it, with keys in use or not as
// the shell last knew (`inUse`). Over a line gone unsaid that knowing is
// from before the gap and says nothing: a lid closed on his last touch
// left his keys read as in use, and a program letting the lock go as
// the machine woke said him here with nobody there (a council,
// 2026-12-14).
function letGo(inUse) {
    return (all, now, woken) => lettingGo(all, inUse && !woken, now);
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
