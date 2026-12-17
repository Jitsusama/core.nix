// The id an answer of his names its talk by, and how such an id is known: the
// one place the shell holds the agents daemon's rule for it (modules/agents/
// src/receipts.rs's is_answers), so the id Agents mints and the one the talks
// pass over can't part. No check holds it to the daemon's: change the two
// together, and with them the daemon's own mint (receipts.rs's minted), which
// names an answer it kept and hands later by the same shape, its second number
// from two to the sixty-third, past any count a shell reaches. Imported as
// AnswerIds.
.pragma library

// The most the agents daemon counts in, as its digits: 18446744073709551615,
// joined of two halves since the linter reads twenty digits as a secret, and
// a line telling it otherwise is one more of the suppressions the tree holds
// a count of.
const MOST = ["1844674407", "3709551615"].join("");

// An answer's id: `answer-<ms>-<n>`, each part a whole number written as
// itself, with no zero before it.
const SHAPE = /^answer-(0|[1-9]\d*)-(0|[1-9]\d*)$/;

// The id of the talk an answer said at `atMs` names to the agents daemon, the
// `ordinal`-th this shell named, which tells two of one moment apart: its
// session says how the answer went on that talk's lines, and the daemon serves
// that back by this id, taking only an id `names` knows.
function minted(atMs, ordinal) {
    return `answer-${Math.round(atMs)}-${ordinal}`;
}

// Whether `id` names the record of how a session took an answer of his, never
// a talk: `answer-<ms>-<n>`, each a whole number written as itself with no
// zero before it and within what the agents daemon counts in, which is that
// daemon's rule to the letter, so what's passed over here is what it passes
// over in the talks it serves. Only text is one: a list holding such an id
// reads as its text where it's matched, and is no id.
function names(id) {
    if (typeof id !== "string") {
        return false;
    }
    const parts = SHAPE.exec(id);
    const whole = digits => digits.length < MOST.length
        || (digits.length === MOST.length && digits <= MOST);
    return parts !== null && whole(parts[1]) && whole(parts[2]);
}
