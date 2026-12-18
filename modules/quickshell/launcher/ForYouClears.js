// What dd says on a row of For You where it ends nothing, in place of the
// bare "nothing to end" every other row says: a menu holds entries and is
// none; History keeps what it lists; an act inside an entry is the entry's,
// cleared from the entry's own line; a session's ask that dd can't
// clear says which way is open instead (askRefusal); and a to-do the
// to-do daemon gives no way to clear says so (O3RDTN's design,
// 2026-12-18: "dd is never met with silence"). And what it says once it
// cleared, since dd on an entry clears it. Apart from the view, so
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

// Which refusal dd gives on what a session asks him, "" where it clears
// it (DM2UB0's terms, 2026-12-18). It clears one its session ends a
// reply on, a question or a blocked run served with no answers, awake or
// parked, in reach or out of it, and a look a session raised only to
// show him something (`shows`): his clearing is kept at his side and its
// session told, and nothing more is owed it. It clears none whose
// session this machine only hears of (`far`), which a clear can't reach
// yet ("stub"); none served with answers, whose question a clear can't
// close yet ("question"); and none that a panel in its session's window
// holds, an approval or a secret asked for, or a question its ask tool
// holds there (`panel`, heldByPanel), which only that window answers
// ("guard").
function askRefusal(ask) {
    if (ask.far === true) {
        return "stub";
    }
    if (ask.answers === true) {
        return "question";
    }
    if (ask.panel === true) {
        return "guard";
    }
    return ask.shows === true || ask.kind === "question" || ask.kind === "blocked" ? "" : "guard";
}

// Whether a question served with no answers is one a panel holds in its
// session's window, rather than one its session ended a reply on: pi's
// harness says both as a question, and a panel holds its run open, so
// the machine's line of a clearing would wait behind it unread while
// its row stood nowhere (a council, 2026-12-18). It is a panel where
// its session is mid-run (`presence.busy`) and the ask began (`since`)
// no earlier than that run did (`presence.since`): one that stood
// before the run is a reply's, which stands through its session's
// later runs. Where either says no time, a run under way says panel.
function heldByPanel(presence, kind, since) {
    if (kind !== "question" || presence?.busy !== true) {
        return false;
    }
    const ran = Date.parse(String(presence.since ?? ""));
    const asked = Date.parse(String(since ?? ""));
    return !(Number.isFinite(ran) && Number.isFinite(asked) && asked < ran);
}

// Whether a row is met inside For You, `trail` the rows stepped into to
// reach it, outermost first: For You's own row, or one a step into it led to.
function within(trail, row) {
    return row.key === FOR_YOU || trail.some(step => step.key === FOR_YOU);
}

// Whether a row is a menu of For You's: its own row or a holder inside it,
// which dd and ss refuse as no entry (refusal). The foot at rest tells one
// from an entry by Return's word, "in" where an entry's is "open", as those
// refusals end. A holder a search finds outside For You is none.
function menuWithin(trail, row) {
    return within(trail, row) && menu(row);
}

// Which refusal one row gives, by its name among the words (frame.json's
// operators.unended), or "" where it gives none. A row met with no step
// into For You, as a search finds one, gives only the one it says itself
// (`unended`, as a session's ask dd can't clear does); within, a menu gives its
// own before anything else, History's entries are kept whatever they are,
// and an act gives the entry's only where dd on the entry's own line
// would end it.
function refusal(trail, row, ends) {
    if (!within(trail, row)) {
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
// one row's own refusal, else that there was nothing to end. `trail` is
// the rows stepped into, outermost first, `ends` whether a row has an
// ending of its own, and `words` the operators' words (frame.json). A
// refusal that names the way on by the row's Return says the word that
// row's Return goes by (`unendedVerb`), never a fixed one, and names no
// Return where the row has none, as one riding its machine's redial.
function said(trail, rows, ends, words) {
    const which = rows.length === 1 ? refusal(trail, rows[0], ends) : "";
    const verb = String(rows[0]?.unendedVerb ?? "");
    const line = words.unended?.[which] ?? words.nothing;
    return verb === "" ? line.replace("\u21b5 {verb} \u00b7 ", "") : line.replace("{verb}", verb);
}

// What the foot says once dd has cleared what u can bring back, until
// the next key: one clear's own line where it says one (`tells`), as
// the safe word's says nothing resumed; else that it cleared, how many, and
// how many rows it passed over where any. Null where any of `actions`
// is no clear (`cleared`), which the launcher says in its own words.
function doneSaid(actions, passed, words) {
    if (!actions.every(action => action.cleared === true)) {
        return null;
    }
    const line = actions.length === 1 && passed === 0 ? actions[0].tells ?? words.clearedOne
        : passed > 0 ? words.clearedSome : words.cleared;
    return (line ?? "").replace("{count}", String(actions.length))
        .replace("{passed}", String(passed));
}
