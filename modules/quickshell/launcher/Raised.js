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
