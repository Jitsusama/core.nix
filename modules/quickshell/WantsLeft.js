.pragma library
.import "WantSums.js" as Sums
.import "WantsSaved.js" as Saved

// The asks Joel put off with Not Now, as Sessions.qml keeps them through
// the shell's restarts, by their session's address in capitals: one
// there as itself, and where he put off more than one thing a session
// asks, a list of them, the last put off last. Each says the name of the
// ask he put off, as the agents daemon names one (who asks, and its own
// id or its kind and when it began: its `known`), its kind, when he put
// it off, and whether he has been to that session since.
//
// pi's harness stamps a new beginning each time a session takes a turn
// and ends wanting him again, so held to the name alone an ask he put off
// was back at each (four times in 106 minutes from one session,
// 2026-12-07; Joel, 2026-12-06: a row he takes out "stays gone"). Until
// he has been to its session, an ask of the same kind there is the same
// ask. Once he has, the name standing then is the one put off, and what
// the session asks after needs him: the same rule a session's ask under
// For You's Agents keeps once that row is taken out
// (launcher/ForYouGone.js), with the same end (launcher/ForYouAsks.js's
// OUT_FOR): he may have been to it by a way the shell can't see, so an
// ask raised twelve hours or more after he put one off needs him.
//
// But for an ask that offers him answers and isn't the one he put off.
// What a session says as its turn ends is new words each time, so words
// alone tell nothing. An ask with answers is one its session raised on
// purpose, a look it points at or a call it holds or a question with
// choices, and the harness says such a one again letter for letter. So
// one of the kind whose words and answers are others is a new ask, and
// needs him: he put off a session's look, the session did what he asked
// and raised another with three answers four minutes on, and it rang for
// nothing and was listed nowhere until he went there by himself (Joel's
// desktop, 2026-12-11, 23:03 to 23:12 UTC). Each is kept with a mark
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
// One kept before marks were says none, and hides every ask of its kind
// as it did, as does one he has been to, which is held to a name. One
// kept before kinds were is a bare name, held to that name alone, and so
// is whatever else says no plain "not been to" or no time: what the
// file holds is anyone's to write, and the narrow reading hides least. A
// shell from before this reads none of the new shape, so a switch back
// shows each ask put off again, and its next put-off writes the file
// without them.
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

// How long after he put an ask off one of its kind raised anew is still
// that ask, in milliseconds: twelve hours, judged by when the ask was
// raised and never by the clock, so nothing comes back with no turn of
// its session behind it.
const OUT_FOR = 43_200_000;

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
        return kept === "" ? null : { known: kept, kind: "", visited: true, at: 0 };
    }
    const known = typeof kept?.known === "string" ? kept.known : "";
    if (known === "") {
        return null;
    }
    const at = Number.isFinite(kept.at) ? kept.at : 0;
    const entry = { known, kind: String(kept.kind ?? ""), visited: kept.visited !== false, at };
    const marked = isMark(kept.mark) ? Object.assign(entry, { mark: kept.mark }) : entry;
    const whole = isMark(kept.whole) ? Object.assign(marked, { whole: kept.whole }) : marked;
    const summed = Sums.isSum(kept.sum) ? Object.assign(whole, { sum: kept.sum }) : whole;
    return Saved.carried(summed, kept);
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

// Whether `ask` offers answers and is another than the one put off was:
// a new ask, whatever its kind. By the daemon's sum of each where both
// say one, the ask's as it is or as it was; else by their marks, weighed with what each asks in whole
// where the one put off was kept with that.
function another(entry, ask) {
    if (Sums.isSum(entry.sum) && Sums.isSum(ask?.sum) && markOf(ask) !== "") {
        return !Sums.alike(entry, ask);
    }
    if (isMark(entry.whole)) {
        const whole = wholeMarkOf(ask);
        return whole !== "" && whole !== entry.whole;
    }
    const mark = markOf(ask);
    return isMark(entry.mark) && mark !== "" && mark !== entry.mark;
}

// Whether `ask` there, the daemon's want record (its `known` and, as
// `wants`, its kind), is the one put off. One under its very name is,
// but one that offers answers and that the daemon sums otherwise.
function same(entry, ask) {
    const known = String(ask?.known ?? "");
    if (entry === null || known === "") {
        return false;
    }
    if (entry.known === known) {
        return !Sums.isSum(entry.sum) || !Sums.isSum(ask?.sum)
            || Sums.alike(entry, ask) || markOf(ask) === "";
    }
    return !entry.visited && entry.kind !== "" && entry.kind === String(ask?.wants ?? "")
        && Date.parse(String(ask?.since ?? "")) < entry.at + OUT_FOR && !another(entry, ask);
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
    const all = askedBy(record);
    return entriesOf(was?.[String(address).toUpperCase()])
        .find(entry => sameAmong(entry, ask, all))?.known ?? "";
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
// one with no name leaves them as they were.
function left(was, address, ask, at) {
    const known = String(ask?.known ?? "");
    const where = String(address).toUpperCase();
    if (known === "") {
        return was ?? {};
    }
    const next = {};
    const others = Object.keys(was ?? {}).filter(each => each !== where);
    for (const each of others.slice(-KEPT)) {
        next[each] = was[each];
    }
    const beside = entriesOf(was?.[where]).filter(entry => entry.known !== known);
    const kept = { known, kind: String(ask?.wants ?? ""), visited: false, at, mark: markOf(ask) };
    const unweighed = ask?.withheld === true && String(ask?.whole ?? "") === "";
    const weighed = unweighed ? kept : Object.assign(kept, { whole: wholeMarkOf(ask) });
    next[where] = keptAs(beside.slice(1 - KEPT_EACH).concat([
        Sums.isSum(ask?.sum) ? Object.assign(weighed, { sum: ask.sum }) : weighed]));
    return next;
}

// Those that still stand, given the daemon's want records by address: one
// that nothing its session now asks is, is let go; one whose session says
// no want now is kept, since one starting again says its ask as it was.
// Any thing asked that is it by name or by kind keeps it: where its
// name stands there the name keeps it, so what else is asked needn't
// be weighed as it is for which ask is the one put off (sameAmong).
// One kept with no sum takes that of the ask under its own name where
// that ask offers answers and the marks kept vouch for it (summedBy),
// and one kept under the sum its ask had takes the one it has.
function standing(was, records) {
    const next = {};
    for (const at of Object.keys(was ?? {})) {
        const now = records?.[at];
        const all = askedBy(now);
        const entries = entriesOf(was[at]);
        const stand = entries.filter(entry => now === undefined
            || all.some(one => same(entry, one)))
            .map(entry => Sums.summedNow(summedBy(entry, all), all));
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
// `all`, where it was kept with none and he hasn't been there since:
// put off before the daemon served sums, the ask raised anew was only
// held to be it, and Agents' row stood in alert with For You quiet (a
// council, 2026-12-12). Only from one that offers answers and weighs
// the same by the marks kept. A name is kept through every ask raised
// over one that offers none, of which nothing is weighed, and through
// other words said under one counted raising: that other ask's sum
// quieted it under later names (two councils after, that day).
function summedBy(entry, all) {
    const stood = entry.visited || Sums.isSum(entry.sum) ? undefined
        : all.find(one => String(one?.known ?? "") === entry.known);
    return Sums.isSum(stood?.sum) && markOf(stood) !== "" && !another(entry, stood)
        ? Object.assign({}, entry, { sum: stood.sum }) : entry;
}

// The same once Joel has been to the session at `address`, `record` what
// the daemon says it asks then, if anything: each one put off is from
// then the name of what stands for it alone, so what stands stays out
// and the next it raises needs him. Where he was there until `at`, in
// milliseconds, an ask begun after is none he saw, and the name he put
// off is kept. One been to already, or a session with none put off,
// changes nothing, and `was` itself is given back.
function visited(was, address, record, at) {
    const where = String(address).toUpperCase();
    const entries = entriesOf(was?.[where]);
    if (entries.every(entry => entry.visited)) {
        return was ?? {};
    }
    const all = askedBy(record);
    const been = entry => {
        if (entry.visited) {
            return entry;
        }
        const stood = all.find(one => sameAmong(entry, one, all)
            && !(Date.parse(String(one?.since ?? "")) > at));
        const known = stood === undefined ? entry.known : String(stood.known);
        return Saved.carried({ known, kind: entry.kind, visited: true, at: entry.at }, entry);
    };
    const next = Object.assign({}, was);
    next[where] = keptAs(entries.map(been));
    return next;
}

// The addresses with an ask put off whose session he hasn't been to
// since, for what watches where he goes to ask of those alone.
function unvisited(was) {
    return Object.keys(was ?? {})
        .filter(at => entriesOf(was[at]).some(entry => !entry.visited));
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
// surface at all (a later council that day). And only until he has
// been to its session: the one standing as he went there and left
// takes the name kept from then, and what its session raises after
// shows in Agents, as it rings here.
//
// `was` the asks he put off; `records` the daemon's want records by
// address; `renewed` the names asked for and not yet said put off, each
// with its session's address; `stood` the names asked for so far as
// standing for each ask he put off. Gives `ask`, each { address, known }
// to ask not-now of, one standing for another saying which
// (`standsFor`); `asked` as it stands after: one the daemon says is put
// off, or that its session asks no longer, is forgotten, so its next
// letting go is asked of anew, and one the daemon refuses is asked
// once; and `stood` as it stands after, of the asks still put off.
function again(was, records, renewed, stood) {
    const next = {};
    const stand = {};
    const ask = [];
    for (const { address, entry } of unvisitedEach(was)) {
        const key = `${address}\n${entry.known}`;
        const due = dueFor(entry, askedBy(records?.[address]), stood?.[key]);
        for (const known of due.names) {
            // Asked of the list itself and never of `next`, where a
            // name every object bears read as asked for already.
            const first = !ask.some(one => one.known === known);
            if (first && renewed?.[known] !== address) {
                ask.push(known === entry.known ? { address, known }
                    : { address, known, standsFor: entry.known });
            }
            next[known] = address;
        }
        if (due.stood.length > 0) {
            stand[key] = due.stood;
        }
    }
    return { ask, asked: next, stood: stand };
}

// Each ask he put off whose session he hasn't been to since, with its
// session's address.
function unvisitedEach(was) {
    return [].concat(...Object.keys(was ?? {}).map(address => entriesOf(was[address])
        .filter(entry => !entry.visited).map(entry => ({ address, entry }))));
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
    const next = {};
    for (const name of Object.keys(asked ?? {})) {
        if (name !== String(known ?? "") || asked[name] !== upper) {
            next[name] = asked[name];
        }
    }
    return next;
}

// The asks put off as their file keeps them; anything else there, or a
// file that isn't one, is none. One put off at a time ahead of `now`,
// the clock in milliseconds, is read as saying no time, which holds it
// to its name alone: the file is anyone's to write, and a time far
// ahead hid every ask of its kind for good.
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
