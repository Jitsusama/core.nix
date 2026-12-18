.pragma library
.import "WantSums.js" as Sums
.import "WantsCleared.js" as Cleared
.import "WantsSaved.js" as Saved

// The asks Joel saved for later or cleared, as Sessions.qml keeps them
// through the shell's restarts, by their session's address in capitals:
// one there as itself, and where he took more than one thing a session
// asks out of what needs him, a list of them, the last taken last. Each
// says the name of the ask, as the agents daemon names one (who asks,
// and its own id or its kind and when it began: its `known`), its kind
// and when he pressed, and one he cleared says so (WantsCleared.js).
//
// pi's harness stamps a new beginning each time a session takes a turn
// and ends wanting him again, so held to the name alone an ask he put off
// was back at each (four times in 106 minutes from one session,
// 2026-12-07; Joel, 2026-12-06: a row he takes out "stays gone"). So an
// ask of the same kind there is the same ask, until what it asks is
// new: nothing puts a row back unless what it asks changed (DM2UB0's
// terms, 2026-12-18). Having been to its session brings nothing back,
// and no clock does: until that day an ask he put off was back once the
// keys had stayed in its session's window, or twelve hours on, neither
// a thing he did to it (O3RDTN's design, 2026-12-18: a thing is read
// only by a key of his whose foot said it would be).
//
// What it asks is new where the daemon sums it otherwise (below), an
// ask that offers no answers among them: its session is told as he
// saves or clears one to ask anew only if what it asks changes, and
// the harness says an ask its reply stands on again word for word.
// Where either says no sum, an ask that offers answers is weighed by
// marks of what it says: he put off a session's look, the session did
// what he asked and raised another with three answers four minutes on,
// and it rang for nothing and was listed nowhere until he went there by
// himself (Joel's desktop, 2026-12-11, 23:03 to 23:12 UTC). Each is kept with a mark
// of what the one put off said and offered (`mark`), a sum and never
// the words, "" where it offered none, and with a mark of that and
// what it asked in whole (`whole`), which the daemon serves beside the
// line where an ask says more than its line: two calls of one line and
// the same answers that would run other commands were one ask held to
// the line alone (a council, 2026-12-12). One kept before the whole
// was weighed says the first mark alone and is held by it, as it was,
// and so is one whose whole the daemon held back (`withheld`, and no
// whole served): its line and answers are all that can be weighed of
// it. The daemon says `withheld` of a held line beside a whole it
// serves as well (its wants.rs's weighed), and that whole is kept:
// dropped, another ask of the kind with a held line and the same
// answers was the one put off whatever it asked in whole, and rang
// for nothing (a council, 2026-12-12).
//
// Those marks are of what the daemon serves, which is less than an ask
// says: a look whose file was revised and raised again, and a call
// whose answers were described to do another thing, were one ask by
// them (a later council that day). The daemon serves a sum of all an
// ask says (`sum`, its wants/summed.rs), kept beside the marks, and
// where the one put off and the one standing both say one it alone
// tells them apart. One kept with none, as before sums were, is held
// by its marks until its own name is served with one, which it takes
// where that ask offers answers (summedBy); beside an ask served with
// none, as a want that says nothing is, it is held by its marks.
//
// One kept before kinds were is a bare name, held to that name alone,
// and so is one that says neither a mark nor a sum, until that name is
// served with a sum, which it takes (summedBy): what the file holds is
// anyone's to write, and the narrow reading hides least. One kept
// while being at its session counted may say whether he had been
// there (`visited`), which nothing reads now; a shell from before this
// reads one that says none as been to, and holds it to its name alone.
//
// Each thing a session asks is put off by itself (the daemon serves what
// stands beside the first, `also`): held one to a session, putting off
// a look laid beside a question let the question go, and a second ask of
// the kind put off read as the one put off while that one still stood
// there under its own name. So a kind stands for the ask put off only
// while nothing its session asks bears the name he put off: with that
// one standing, it is the one, and whatever else is asked is another.

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end as sessions come and go.
const KEPT = 500;
// And how many of one session's, the newest kept: more than a session
// asks him at once, so none he put off is forgotten while it stands.
const KEPT_EACH = 8;

// The most names the daemon is asked to put off as standing for one
// ask he put off: more raisings anew than a session makes of one call
// before he goes to it. A session naming its ask anew at each making
// had the daemon asked at each, a journal line and the daemon's file
// written whole for every one, with nothing to end it (a council,
// 2026-12-12). Past it Agents' row says the ask, as it does of one the
// shell only holds to be his.
const STOOD_AT_MOST = 8;

// How much of a digest a mark keeps: sixteen hex digits tell any two asks
// of one session apart.
const MARK_LENGTH = 16;
const MARK = /^[0-9a-f]{16}$/u;

// The mark of what `ask`, the daemon's want record, says and offers:
// its line as the daemon serves it and each answer's value and label, in
// the order offered. "" where it offers none.
function markOf(ask) {
    const offered = Array.isArray(ask?.answers?.choices) ? ask.answers.choices : [];
    if (offered.length === 0) {
        return "";
    }
    const said = [String(ask.said ?? "")]
        .concat(offered.map(one => `${String(one?.value ?? "")}\n${String(one?.label ?? "")}`));
    return Qt.md5(JSON.stringify(said)).slice(0, MARK_LENGTH);
}

// The mark of that with what `ask` asks in whole, where it says more
// than its line: the first mark itself where it doesn't, so an ask of
// one line is marked the same either way.
function wholeMarkOf(ask) {
    const mark = markOf(ask);
    const whole = String(ask?.whole ?? "");
    return mark === "" || whole === "" ? mark
        : Qt.md5(JSON.stringify([mark, whole])).slice(0, MARK_LENGTH);
}

// Whether `kept` is a mark as one is kept: "" for an ask that offered no
// answers, or a sum. Anything else there, or nothing, as in one kept
// before marks were, is none, and the entry says none.
function isMark(kept) {
    return kept === "" || (typeof kept === "string" && MARK.test(kept));
}

// One as it's kept, read: null where it's none.
function entryOf(kept) {
    if (typeof kept === "string") {
        return kept === "" ? null : { known: kept, kind: "", at: 0 };
    }
    const known = typeof kept?.known === "string" ? kept.known : "";
    if (known === "") {
        return null;
    }
    const at = Number.isFinite(kept.at) ? kept.at : 0;
    const entry = { known, kind: String(kept.kind ?? ""), at };
    const marked = isMark(kept.mark) ? Object.assign(entry, { mark: kept.mark }) : entry;
    const whole = isMark(kept.whole) ? Object.assign(marked, { whole: kept.whole }) : marked;
    const summed = Sums.isSum(kept.sum) ? Object.assign(whole, { sum: kept.sum }) : whole;
    return Cleared.carried(Saved.carried(summed, kept), kept);
}

// Those kept for one session, read: one, a list of them, or none.
function entriesOf(kept) {
    return (Array.isArray(kept) ? kept : [kept]).map(entryOf).filter(entry => entry !== null);
}

// Those as they're kept: one as itself, as it always was, so a shell
// from before lists read it still, and more as a list.
function keptAs(entries) {
    return entries.length === 1 ? entries[0] : entries;
}

// Each thing the daemon's want record for a session says it asks him,
// none where it serves no record.
function askedBy(record) {
    return record === undefined || record === null ? [] : everyAsked(record);
}

// Whether `ask` is another than the one kept was: a new ask, whatever
// its kind. By the daemon's sum of each where both say one, the ask's
// as it is or as it was, whether or not it offers answers; else, of one
// that offers answers, by their marks, weighed with what each asks in
// whole where the one kept was kept with that. One he cleared, which
// nothing brings back from History, is another where only one says a sum.
function another(entry, ask) {
    if (Sums.isSum(entry.sum) && Sums.isSum(ask?.sum)) {
        return !Sums.alike(entry, ask);
    }
    if (entry.cleared === true && (Sums.isSum(entry.sum) || Sums.isSum(ask?.sum))) {
        return true;
    }
    if (isMark(entry.whole)) {
        const whole = wholeMarkOf(ask);
        return whole !== "" && whole !== entry.whole;
    }
    const mark = markOf(ask);
    return isMark(entry.mark) && mark !== "" && mark !== entry.mark;
}

// Whether `ask` there, the daemon's want record (its `known` and, as
// `wants`, its kind), is the one kept. One under its very name is, but
// one the daemon sums otherwise. One of its kind under another name is
// too, unless it is another (`another`), where the one kept says what
// it was weighed by, a mark or a sum: one that says neither is held to
// its name alone. One carried from Agents' row stands for what its row
// did, until it takes the name of the ask it stands for (standing).
function same(entry, ask) {
    const known = String(ask?.known ?? "");
    if (entry === null || known === "") {
        return false;
    }
    if (entry.row !== undefined) {
        return Saved.stoodFor(entry, ask);
    }
    if (entry.known === known) {
        return !Sums.isSum(entry.sum) || !Sums.isSum(ask?.sum) || Sums.alike(entry, ask);
    }
    return (isMark(entry.mark) || Sums.isSum(entry.sum)) && entry.kind !== ""
        && entry.kind === String(ask?.wants ?? "") && !another(entry, ask);
}

// Whether `ask` is shown to be the one put off, where `same` may only
// hold it to be: by the daemon's sum of all each says, or by its name
// where either says none. A question keeps its name through each one
// raised over it, and by the name a new one was shown to be his, quiet
// in Agents' row too (a council, 2026-12-12). One only held keeps the
// bell quiet, since Agents' row says what is so.
function shown(entry, ask) {
    return Sums.isSum(entry.sum) && Sums.isSum(ask?.sum) ? Sums.alike(entry, ask)
        : entry.known === String(ask?.known ?? "");
}

// The same, among everything its session asks now (`all`): with the one
// he put off standing there under its own name, only that one is it.
function sameAmong(entry, ask, all) {
    if (!same(entry, ask)) {
        return false;
    }
    return entry.known === String(ask.known)
        || !all.some(one => String(one?.known ?? "") === entry.known);
}

// Whether Joel put off `ask`, a thing the session at `address` asks him;
// `record` is the daemon's want record of that session, for what else it
// asks, where the caller has it.
function isLeft(was, address, ask, record) {
    return leftAs(was, address, ask, record) !== "";
}

// Which ask he put off `ask` is held to be, by that one's name: ""
// where it is held to be none.
function leftAs(was, address, ask, record) {
    return heldBy(was, address, ask, record)?.known ?? "";
}

// The same as what is kept of that one, null where it is held to be
// none: whether he cleared it is read from this.
function heldBy(was, address, ask, record) {
    const all = askedBy(record);
    return entriesOf(was?.[String(address).toUpperCase()])
        .find(entry => sameAmong(entry, ask, all)) ?? null;
}

// Each thing a session asks him, as the daemon's want record says them:
// what it leads with, then whatever else stands beside that (`also`,
// modules/agents's wants.rs), the oldest first as the daemon lists
// them. Each is shaped as the record is and says whose it is, and one
// from beside says so (`beside`), since its session's presence speaks of
// it elsewhere than of the first (SessionLines.js's wantStood).
function everyAsked(record) {
    const address = String(record?.address ?? "");
    const beside = Array.isArray(record?.also) ? record.also : [];
    return [record].concat(beside.map(one => Object.assign({}, one, { address, beside: true })));
}

// Those of them the daemon says ring, parted by whether theirs is the
// ask he put off there.
function parted(record, was, off) {
    return everyAsked(record).filter(one => one?.rings === true
        && isLeft(was, record?.address, one, record) === off);
}

// What a session asks him that rings: each thing by itself, never the
// session once. A session that laid a look for him while its question
// stood rang for the question alone, so the look made no sound, had no
// notice and left no line, and he found it by going there (his desktop,
// 2026-12-12, a look laid twenty minutes into a question).
function ringing(record, was) {
    return parted(record, was, false);
}

// What a session asks him that the daemon says rings and that rings
// for nothing here, being the ask he put off.
function hushed(record, was) {
    return parted(record, was, true);
}

// The asks put off with one more, put off at `at`, in milliseconds, the
// last put off kept last, beside what else he put off of its session's;
// one with no name leaves them as they were. Room is made of what he
// saved alone: a session or an ask he cleared is never let go for it
// (WantsCleared.js's fitted bounds those).
function left(was, address, ask, at) {
    const known = String(ask?.known ?? "");
    const where = String(address).toUpperCase();
    if (known === "") {
        return was ?? {};
    }
    const next = {};
    const cleared = entry => entry.cleared === true;
    const others = Object.keys(was ?? {}).filter(each => each !== where);
    const roomy = others.filter(each => !entriesOf(was[each]).some(cleared)).slice(-KEPT);
    for (const each of others.filter(one => roomy.includes(one)
        || entriesOf(was[one]).some(cleared))) {
        next[each] = was[each];
    }
    const beside = entriesOf(was?.[where]).filter(entry => entry.known !== known);
    const saved = beside.filter(entry => !cleared(entry)).slice(1 - KEPT_EACH);
    next[where] = keptAs(beside.filter(entry => cleared(entry) || saved.includes(entry))
        .concat([made(ask, at)]));
    return next;
}

// What is kept of `ask`, taken out of what needs him at `at`: its name,
// its kind, and what it is weighed by, its marks and the daemon's sum.
function made(ask, at) {
    const kept = { known: String(ask.known), kind: String(ask?.wants ?? ""), at,
        mark: markOf(ask) };
    const unweighed = ask?.withheld === true && String(ask?.whole ?? "") === "";
    const weighed = unweighed ? kept : Object.assign(kept, { whole: wholeMarkOf(ask) });
    return Sums.isSum(ask?.sum) ? Object.assign(weighed, { sum: ask.sum }) : weighed;
}

// `entry`, one carried from Agents' row, as the ask it stands for among
// `all`, once one is served: under that ask's name and weighed as it
// is, saved when its row was taken out and owed no telling. As it is
// where none is served, and any other entry as itself.
function named(entry, all) {
    const stood = entry.row === undefined ? undefined : all.find(one => same(entry, one));
    return stood === undefined ? entry : made(stood, entry.at);
}

// Those that still stand, given the daemon's want records by address: one
// that nothing its session now asks is, is let go; one whose session says
// no want now is kept, since one starting again says its ask as it was.
// Any thing asked that is it by name or by kind keeps it: where its
// name stands there the name keeps it, so what else is asked needn't
// be weighed as it is for which ask is the one put off (sameAmong).
// One kept with no sum may take its ask's (summedBy), and one kept
// under the sum its ask had takes the one it has. One carried from
// Agents' row takes the name of the ask it stands for. One he cleared is
// kept while its session asks nothing of its kind (a council, 2026-12-18).
function standing(was, records) {
    const next = {};
    for (const at of Object.keys(was ?? {})) {
        const now = records?.[at];
        const all = askedBy(now);
        const entries = entriesOf(was[at]);
        const outlasts = entry => entry.cleared === true && Sums.isSum(entry.sum)
            && !all.some(one => String(one?.wants ?? "") === entry.kind);
        const stand = entries.filter(entry => now === undefined
            || all.some(one => same(entry, one)) || outlasts(entry))
            .map(entry => Sums.summedNow(summedBy(named(entry, all), all), all));
        const asWas = stand.length === entries.length
            && stand.every((entry, index) => entry === entries[index]);
        if (asWas && stand.length > 0) {
            next[at] = was[at];
        } else if (stand.length > 0) {
            next[at] = keptAs(stand);
        }
    }
    return next;
}

// `entry` with the sum of the ask standing under its own name among
// `all`, where it was kept with none: put off before the daemon served
// sums, the ask raised anew was only held to be it, and Agents' row
// stood in alert with For You quiet (a council, 2026-12-12). One kept
// with a mark takes it only from an ask that offers answers and weighs
// the same by those marks: a name is kept through every ask raised
// over one that offers none, and through other words under one counted
// raising, whose sum quieted it under later names (two councils after,
// that day). One that says no mark is held to its name already, so it
// takes what stands there, and its kind too (DM2UB0, 2026-12-18).
function summedBy(entry, all) {
    const stood = Sums.isSum(entry.sum) ? undefined
        : all.find(one => String(one?.known ?? "") === entry.known);
    const bare = entry.mark === undefined;
    const vouched = bare || (markOf(stood) !== "" && !another(entry, stood));
    return Sums.isSum(stood?.sum) && vouched ? Object.assign({}, entry, { sum: stood.sum },
        bare && entry.kind === "" ? { kind: String(stood.wants ?? "") } : {}) : entry;
}

// What to ask the agents daemon now. It holds an ask put off for an hour
// (modules/agents/src/wants.rs) and past it served the session as needing
// him again: Agents' own row for it stood in alert and its orchestration
// counted it, while For You stayed quiet and no key was left to quiet it,
// the row he put off being gone (a review round's finding, 2026-12-07).
// So once the daemon says the ask he put off is put off no longer, the
// shell asks it to put that ask off again: his own ask, said again, and
// no word the daemon doesn't know. An ask shown to be the one he put
// off (`shown`) is asked for too, by the name it stands under: the
// daemon names an ask by its raising, so the same call asked anew
// bears another name and the daemon served it as needing him, Agents'
// row in alert once more with For You and the bell quiet (a council,
// 2026-12-12). One the shell only holds to be his is asked of nothing,
// and Agents shows it: asked for as well, a new question at a turn's
// end and a call that would run another command needed him on no
// surface at all (a later council that day).
//
// `was` the asks he put off; `records` the daemon's want records by
// address; `renewed` the names asked for and not yet said put off, each
// with its session's address; `stood` the names asked for so far as
// standing for each ask he put off. Gives `ask`, each { address, known }
// to ask not-now of, one standing for another saying which
// (`standsFor`) and one he cleared saying so (`cleared`), which the
// daemon holds by its hour and never saves for later; `asked` as it
// stands after: one the daemon says is put off, or that its session
// asks no longer, is forgotten, so its next letting go is asked of
// anew, and one the daemon refuses is asked once; and `stood` as it
// stands after, of the asks still put off.
function again(was, records, renewed, stood) {
    const next = {};
    const stand = {};
    const ask = [];
    for (const { address, entry } of putOffIn(was)) {
        const key = `${address}\n${entry.known}`;
        const due = dueFor(entry, askedBy(records?.[address]), stood?.[key]);
        for (const known of due.names) {
            // Asked of the list itself and never of `next`, where a
            // name every object bears read as asked for already.
            const first = !ask.some(one => one.known === known);
            if (first && renewed?.[known] !== address) {
                ask.push(askOf(address, known, entry));
            }
            next[known] = address;
        }
        if (due.stood.length > 0) {
            stand[key] = due.stood;
        }
    }
    return { ask, asked: next, stood: stand };
}

// What to ask not-now of for `entry` under `known`, as `again` gives it.
function askOf(address, known, entry) {
    return Object.assign(known === entry.known ? { address, known }
        : { address, known, standsFor: entry.known },
        entry.cleared === true ? { cleared: true } : {});
}

// Each ask he put off, with its session's address.
function putOffIn(was) {
    return [].concat(...Object.keys(was ?? {}).map(address => entriesOf(was[address])
        .map(entry => ({ address, entry }))));
}

// The names the daemon is to be asked to put off for `entry`, an ask he
// put off, among `all` its session asks now: each shown to be it that
// the daemon doesn't say is put off, and of those under another name
// only as many as bring the names asked for so far (`before`) to
// `STOOD_AT_MOST`. Gives them as `names`, and those standing for it,
// asked for until now, as `stood`.
function dueFor(entry, all, before) {
    const stood = Array.isArray(before) ? before.slice() : [];
    const names = [];
    for (const one of all.filter(each => sameAmong(entry, each, all)
        && shown(entry, each) && each.putOff !== true)) {
        const known = String(one.known);
        const room = stood.length < STOOD_AT_MOST;
        if (known === entry.known || stood.includes(known)) {
            names.push(known);
        } else if (room) {
            names.push(known);
            stood.push(known);
        }
    }
    return { names, stood };
}

// The names asked for without `known` where it is of `address`:
// an ask the daemon wasn't there to hear, as it isn't while it starts
// again at each switch, was asked of nothing, so it is held as asked no
// longer and is asked again once the daemon next says anything. Held as
// asked, it was never asked again, and Agents' row stood in alert with
// For You quiet until its session asked something else (a review
// round's finding, 2026-12-08).
function unheard(asked, address, known) {
    const upper = String(address ?? "").toUpperCase();
    const stays = name => name !== String(known ?? "") || asked[name] !== upper;
    const kept = (next, name) => Object.assign(next, { [name]: asked[name] });
    return Object.keys(asked ?? {}).filter(stays).reduce(kept, {});
}

// The asks put off as their file keeps them; anything else there, or a
// file that isn't one, is none. One put off at a time ahead of `now`,
// the clock in milliseconds, is read as saying no time: the file is
// anyone's to write, and its row says when he pressed.
function read(text, now) {
    let parsed = null;
    try {
        parsed = JSON.parse(text);
    } catch (_unread) {
        parsed = null;
    }
    const next = {};
    const held = parsed !== null && typeof parsed === "object" && !Array.isArray(parsed)
        ? parsed : {};
    for (const at of Object.keys(held)) {
        const entries = entriesOf(held[at])
            .map(entry => entry.at > now ? Object.assign({}, entry, { at: 0 }) : entry);
        if (entries.length > 0 && at !== "__proto__") {
            next[at] = typeof held[at] === "string" ? held[at] : keptAs(entries);
        }
    }
    return next;
}
