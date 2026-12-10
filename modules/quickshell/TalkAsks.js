// Whether a line typed on Super+S's talk line that begins a start asks rather
// than tells (TalkStarts.js's begins): one that asks is the void's, since a
// question that starts a paid cell costs more than a task the void is asked
// to start, so where a line may ask, it asks. Only where its marks stand is
// read, never what its words mean. tests/talk-starts.qml holds it to its
// cases in Qt's own engine.
.pragma library
.import "TalkPuts.js" as Puts

// What rounds a word's end.
const ENDS = /[^a-z0-9]+$/u;

// The marks that ask, his keyboard's and the wide one a pasted line may bear.
const MARKS = ["?", "\uff1f"];

// A mark standing alone that is the word before's: one that asks, with what
// stresses it, or a colon. A dash, an arrow, an ampersand, a face and a word
// in another script are each a word of their own.
const LONE = /^[?!:\uff1f]+$/u;

// A word of marks alone that no word before took (LONE): a face, a dash, an
// arrow. Its colon sets no task off, so ":)" is no colon typed after a word.
const MARKS_ALONE = /^[!-/:-@[-`{-~]+$/u;

// How many words after the thing a line starts may still be only how it
// begins, as "now" and "or not yet": a mark on one of them asks, and a colon
// on one of them sets what follows off as the task.
const AFTER = 3;

// A line of so few words in all is only how it begins, however they fall, so
// only a colon on the thing itself sets a task off in one.
const SHORT = 6;

// Whether a word as typed ends with `mark` among what rounds it.
function endsBy(typed, mark) {
    const end = String(typed ?? "").match(ENDS) ?? [""];
    return end[0].includes(mark);
}

// Whether a word as typed ends by asking, whatever else rounds it: "cell?",
// "cell?!" and a mark standing alone.
function asking(typed) {
    return MARKS.some(mark => endsBy(typed, mark));
}

// His words `typed` with each mark standing alone (LONE) joined to the word
// before it, so "start a cell or not yet ?" asks as "yet?" does and "start
// a cell : mend it" sets its task off. Joined by having no plain letter,
// "&", a dash, a face and a word in another script each lost its place among
// the words counted, and ":)" became a colon on the word before it (a
// council, 2026-12-10).
function joined(typed) {
    const said = [];
    for (const word of typed) {
        if (said.length > 0 && LONE.test(word)) {
            said[said.length - 1] += word;
        } else {
            said.push(word);
        }
    }
    return said;
}

// Whether a line whose thing to start is its word `at` asks rather than tells.
// It asks where the thing bears a mark, or a word before it; where one of the
// AFTER words after it does, whatever leads the thing, since counted from the
// line's first word "please spin up a cloud cell or not yet?" started a paid
// cell; and where its last word does, however far on: read no further than
// the third word, "start a cell or wait for the gate?" and "start a cell in
// the world repo?" each started one (councils, 2026-12-10).
// What a colon sets off is the task, and a task that asks is still a start:
// a colon on the thing, or in a line of more than SHORT words on one of the
// AFTER words after it, where no mark past it is read. A colon in a word of
// marks alone sets nothing off. In a shorter line only the thing's colon
// counts: read on any word from the thing on, "start a cell now: gate red?"
// started a paid cell where it had asked (a council, 2026-12-10).
function asks(typed, at) {
    const said = joined(typed);
    if (said.slice(0, at + 1).some(asking)) {
        return true;
    }
    const ends = Puts.endsAt(said.map(word => (MARKS_ALONE.test(word) ? "" : word)), at);
    if (ends === at) {
        return false;
    }
    const setOff = said.length > SHORT && ends <= at + AFTER;
    const near = said.slice(at + 1, (setOff ? ends : at + AFTER) + 1);
    return near.some(asking) || (!setOff && asking(said[said.length - 1]));
}
