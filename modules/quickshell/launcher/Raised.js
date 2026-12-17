// The count of a raising, as a session says one of what it asks or shows Joel
// (the harness's `raised`, on a want's ask and on a look's record): the
// launcher keeps it with what it drew and sends it back with his answer, so
// the session takes the answer only for the raising he was shown. Kept in one
// place, so every answer reads a count by the same rule.
.pragma library

// `value` as such a count: a whole number from one up that a number holds
// exactly. Null for anything else, which names no raising: sent on, the
// agents daemon refuses a `raised` that's no count before it goes, as the
// session would, which reads one as an answer to nothing it holds. Counts are
// only ever compared for being the same, never for
// which is later, as a session's can go down when it lowers its newest.
function count(value) {
    return Number.isSafeInteger(value) && value > 0 ? value : null;
}

// The count `answers` say for his own words to name, where they list no
// choice and take his words (the agents daemon's wants/own_words.rs,
// `ownRaised`); null for any other, and where it's no count. Under a name of
// its own, read by what an answer names alone (TalkAnswers.js's naming): such
// an ask's raising moves where the ask doesn't, as when its session starts
// again, so read as `raised` is, by the bell and by what holds his Return,
// the same ask rang anew and his words were held back for a count (VV0WMB's
// ruling, 2026-12-17).
function ofWords(answers) {
    const alone = answers?.own === true && Array.isArray(answers?.choices)
        && answers.choices.length === 0;
    return alone ? count(answers.ownRaised) : null;
}
