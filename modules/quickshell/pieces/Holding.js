// What For You holds that waits on Joel, from each source as it stands:
// one count, which For You's row (launcher/Now.qml's waitsNow) reads
// through ForYouHolds.qml (Y2YBTS, 2026-11-09). The margin's one mark
// (pieces/ForYou.qml) said that count too; it now says only how many of
// them need him now, which Now says from its bands (ForYouHolds.qml's
// needs), and is lit for nothing else. It's
// a function of the sources alone, so tests/marks.qml holds it in Qt's
// own engine.
.pragma library

// The sessions wanting Joel that For You lists as rows of their own: not
// one whose want is an action, since that's one of its own items, which
// a session's presence mirrors (harness #907) and For You lists itself,
// so its session's row would say the same thing twice (2026-10-31: four
// items read as eight).
function wanting(sessions) {
    return (Array.isArray(sessions) ? sessions : [])
        .filter(session => session?.presence?.wants?.kind !== "action");
}

// What For You holds, by kind, each a list, from `sources`, any left out
// holding nothing: `wanting`, the sessions that want Joel (wanting()
// keeps those For You lists); `toDo`, what the agents wait on him for
// that he can do now; `looks`, what they left him to look at that waits;
// `given`, what the launcher's other sources give him to do (ForYou.js's
// given); `toReopen`, the sessions there are to reopen, held as one thing
// to do, Reopen Them All, however many; and `notices`, the notices kept, of which one counts while it's
// critical, unread and off the screen, its id not among `onScreen`'s.
// Desktop holds a notice until it's read, and of those only a
// critical one waits on Joel, the rest being what came lately; on screen
// its card says it, as a card or a mark, never both; and one saying a
// to-do (`waits`) is that to-do, counted once among them. `joined`, a
// session's own notices What Needs Me lists under its cell (ForYouCells.js's
// joining), each counts as itself, critical or not, card up or not, since
// its row stands among what needs Joel now, and never again as a notice;
// and none of pi's counts as critical, since Desktop lists none of them
// (Lately.js's LISTED), so it would have no row: one of a session asking
// is its want's, and one of a session gone is its card, which a critical
// one keeps up until Joel acts on it (Notifications.qml). Where it never
// had a card (`held`, as every notice is where the machine draws none),
// one of a session neither here nor to reopen (`lone`, a function of the
// notice: ForYouCells.js's) counts, since Desktop then lists it
// (Lately.js's ours); one of a session to reopen is that to-do, counted
// once. One kept to the history alone (`level`), as a sender Joel muted
// is, counts for nothing however urgent it says it is: counted, it
// would lie as a letter, and stand in the corner where none can lie,
// the one thing its level is set to stop.
function held(sources) {
    const given = sources ?? {};
    const each = name => Array.isArray(given[name]) ? given[name] : [];
    const shown = each("onScreen").map(String);
    const lone = typeof given.lone === "function" ? given.lone : () => false;
    return {
        wanting: wanting(each("wanting")),
        toDo: each("toDo"),
        looks: each("looks"),
        given: each("given"),
        reopen: each("toReopen").length > 0 ? [each("toReopen")] : [],
        notices: each("notices").filter(one => one?.urgency === "critical"
            && one.read !== true && !one.waits && one.level !== "history"
            && !shown.includes(String(one.id))
            && (one.app !== "pi" || one.held === true && lone(one))),
        joined: each("joined")
    };
}

// The looks the to-do daemon streams (modules/to-do's stream.rs), each a
// `look:<id>` record holding its file whole under `look`, as the looks
// folder's files, { file, text }, so Looks.js's looks weighs one heard
// from the stream as it weighs one read from the folder. Its other
// records, and one holding no look, are none.
function lookFiles(records) {
    const all = records !== null && typeof records === "object" ? records : {};
    return Object.keys(all).filter(key => key.startsWith("look:"))
        .map(key => all[key]?.look)
        .filter(look => look !== null && typeof look === "object")
        .map(look => ({ file: `${look.id}.json`, text: JSON.stringify(look) }));
}

// How many things For You holds, of every kind, without the `out` of
// them that sit inside rows Joel took out of For You (launcher/Now.qml's
// takenOut), none where it isn't said. Never under none: the two are
// read from the sources at different moments, so `out` may for a moment
// count one already answered. `more` is how many it holds that `holds`
// doesn't list (ForYouHolds.qml's beside), none where it isn't said: they
// are counted before `out` is taken off, since `out` counts them too.
function count(holds, out, more) {
    const all = holds.wanting.length + holds.toDo.length + holds.looks.length
        + holds.given.length + holds.reopen.length + holds.notices.length
        + holds.joined.length + (more ?? 0);
    return Math.max(0, all - (out ?? 0));
}
