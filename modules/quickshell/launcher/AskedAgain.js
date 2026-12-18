// An ask its session raised anew, asking the same again, after a word of Joel's ended
// the one before: a line he typed there, or an answer or a pick he gave in the
// launcher, which its session replied to and ended on the same ask. A want's id is
// its kind and its start, so the ask raised anew is another want, and nothing kept
// for the one before meets it: said bare, its row read as the system having lost
// his answer. A yes of his is asked for once (his words, 2026-12-18), so an ask
// truly raised again says that it is again (Y2YBTS's ruling, that day).
//
// It is read from the want's own fields as the agents daemon serves them, never from
// its words: a question or a block that says when it first stood (`firstSince`, a
// time earlier than its start, which the harness writes only on a want a word of
// his ended and its session asks again) and bears no mark that he has written to
// it since (`writtenTo`), which is a row of its own, answered and waiting on its
// session. An approval says when it first stood where its session was cut off with
// the gate unanswered, no word of his behind it, so none is read on one. One raised
// changed after his word says that instead (AskChanged.js). For You's row says it
// at its side and in its drawer (Now.qml's askedAgainSaid) and Super+N's letter
// last under what led to it (LetterPile.qml's saysOf), so tests/letters.qml holds
// what both read here.
.pragma library

// The kinds of ask that say when they first stood only after a word of his.
const KINDS = ["question", "blocked"];

// A time given as `text`, in milliseconds, or NaN where it is no text or no time.
function time(text) {
    return typeof text === "string" && text !== "" ? Date.parse(text) : Number.NaN;
}

// When `want`, the agents daemon's record of an ask, was raised again after his
// answer, in milliseconds: its own start. NaN where it is no such ask.
function rose(want) {
    const [first, since] = [time(want?.firstSince), time(want?.since)];
    const again = KINDS.includes(String(want?.wants ?? "")) && first < since;
    const marked = Number.isFinite(time(want?.writtenTo))
        || Number.isFinite(time(want?.changedAfterPersonsWord));
    return again && !marked ? since : Number.NaN;
}

// `words` with its moment filled in, as `clock` says the time it was raised again,
// or "" where `want` is no ask raised again after his answer.
function said(want, words, clock) {
    const at = rose(want);
    return Number.isFinite(at)
        ? String(words ?? "").replace("{clock}", () => String(clock(at))) : "";
}

// The line a letter says of it, apart and kept where what led to the ask is cut, as
// the line of an ask raised changed is (AskChanged.js's line): none where `want` is
// no such ask, and none where the letter says what he answered (`answered`, the
// line Letters.js's againSaid gives), which says that it asks again already.
function line(want, tells, clock, answered) {
    const told = (answered ?? []).length > 0 ? "" : said(want, tells?.askedAgain, clock);
    return told === "" ? [] : [{ said: told, hung: false, apart: true, kept: true }];
}
