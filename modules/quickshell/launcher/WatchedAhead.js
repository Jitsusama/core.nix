.pragma library

// Which place of Agents is watched ahead of a step, and which is let go:
// what MyceliumPlaces.qml decides as the selection rests on a row and as
// the places it holds grow past the most it keeps. Apart from Mycelium.js,
// which says where a step goes, since the two together are more than one
// file holds; tests/mycelium.qml holds both in Qt's own engine.

// Which of the places held lately is let go once they're too many, "" for
// none: never one watched `now`, the longest since held first. And none
// while a place is watched `ahead`: every other place kept is one he was
// in (`passedBy`), so a rest alone costs him none of them, and the place
// watched ahead is kept one past the most until the rest moves or a step
// takes it.
function letGo(lately, now, ahead) {
    if (ahead !== "") {
        return "";
    }
    return lately.find(place => !now.includes(place)) ?? "";
}

// Whether the place watched ahead until now, `was`, is let go with all it
// holds as the watch moves to `ahead`: one no step holds (`wanted`) and
// none held before (`kept`). Its watch is let go then, so what it holds
// goes stale unseen. Kept, it read as a place held from a step before:
// a later rest began no watch of it, and the step drew rows as old as
// his last pass over its row, the selection on one of them, with today's
// coming a round trip on. A closed orchestration's At Rest was missed so,
// under the row the selection stood on (a gate's desktop test, 2026-12-16).
function passedBy(was, ahead, wanted, kept) {
    return was !== "" && was !== ahead && !kept && !wanted.includes(was);
}

// Which place is watched ahead as the selection rests on a row that steps
// to `rests`, "" for none. One whose rows are `held` from before, kept among
// the places held lately, needs none: a step into it draws them at once and
// its own watch brings them up to now. The one watched `ahead` already stays
// so though its rows have come, since the launcher says the rest again as
// the row under it is made again, and a watch let go then would be asked
// anew at the step (B3QV1X, c228b58e).
function aheadOf(rests, ahead, held) {
    return rests === ahead || !held ? rests : "";
}
