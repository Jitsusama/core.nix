// What dd says on a row of For You where it ends nothing, in place of the
// bare "nothing to end" every other row says: a menu holds entries and is
// none; History keeps what it lists; an act inside an entry is the entry's,
// cleared from the entry's own line; a look a session raised only to
// show him something ends as he opens it; and an answer of his that
// reached nobody is cleared by its own Return (O3RDTN's design, 2026-12-18:
// "dd is never met with silence"). Apart from the view, so
// tests/now-moment.qml holds it in Qt's own engine over the rows Now makes.
.pragma library

// For You's own row and its History's, by their keys (Now.qml's waiting
// and historyRow); a source's own History is keyed under the same.
const FOR_YOU = "on:waitingOnYou";
const HISTORY = "on:waiting:history";

// Whether a row holds entries and is none itself: it only steps in, and
// For You files nothing under it as a thing of a kind (Now.qml's forYou),
// where a to-do steps in too and is an entry.
function menu(row) {
    return row.verb === "more" && row.forYou === undefined;
}

// Which refusal one row gives, by its name among the words (frame.json's
// operators.unended), or "" where it gives none. A row met with no step
// into For You, as a search finds one, gives only the one it says itself
// (`unended`, as a look that only shows and an answer that reached
// nobody do); within, a menu gives its
// own before anything else, History's entries are kept whatever they are,
// and an act gives the entry's only where dd on the entry's own line
// would end it.
function refusal(trail, row, ends) {
    if (row.key !== FOR_YOU && !trail.some(step => step.key === FOR_YOU)) {
        return row.unended ?? "";
    }
    if (menu(row)) {
        return "menu";
    }
    const holder = trail[trail.length - 1];
    if (String(holder.key).startsWith(HISTORY)) {
        return "kept";
    }
    if (row.unended) {
        return row.unended;
    }
    return holder.forYou !== undefined && ends(holder) ? "act" : "";
}

// What the foot says where d ended nothing over `rows`, the rows taken:
// one row's own refusal, with what it waits for where it says (`waits`,
// as one its owner keeps for later does), else that there was nothing to
// end. `trail` is the rows stepped into, outermost first, `ends` whether a
// row has an ending of its own, and `words` the operators' words
// (frame.json).
function said(trail, rows, ends, words) {
    const which = rows.length === 1 ? refusal(trail, rows[0], ends) : "";
    return (words.unended?.[which] ?? words.nothing)
        .replace("{waits}", () => String(rows[0]?.waits ?? ""));
}
