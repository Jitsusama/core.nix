.pragma library

// The asks Joel put off with Not Now, as Sessions.qml keeps them through
// the shell's restarts: one for each session, by its address in capitals.
// Each says the name of the ask he put off, as the agents daemon names one
// (who asks, and its own id or its kind and when it began: its `known`),
// its kind, when he put it off, and whether he has been to that session
// since.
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
// the words, "" where it offered none.
//
// One kept before marks were says none, and hides every ask of its kind
// as it did, as does one he has been to, which is held to a name. One
// kept before kinds were is a bare name, held to that name alone, and so
// is whatever else says no plain "not been to" or no time: what the
// file holds is anyone's to write, and the narrow reading hides least. A
// shell from before this reads none of the new shape, so a switch back
// shows each ask put off again, and its next put-off writes the file
// without them.

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end as sessions come and go.
const KEPT = 500;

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
    return isMark(kept.mark) ? Object.assign(entry, { mark: kept.mark }) : entry;
}

// Whether `ask` offers answers and is marked otherwise than the one put
// off was: a new ask, whatever its kind.
function another(entry, ask) {
    const mark = markOf(ask);
    return isMark(entry.mark) && mark !== "" && mark !== entry.mark;
}

// Whether `ask` there, the daemon's want record (its `known` and, as
// `wants`, its kind), is the one put off.
function same(entry, ask) {
    const known = String(ask?.known ?? "");
    if (entry === null || known === "") {
        return false;
    }
    if (entry.known === known) {
        return true;
    }
    return !entry.visited && entry.kind !== "" && entry.kind === String(ask?.wants ?? "")
        && Date.parse(String(ask?.since ?? "")) < entry.at + OUT_FOR && !another(entry, ask);
}

// Whether Joel put off the ask the session at `address` stands on.
function isLeft(was, address, ask) {
    return same(entryOf(was?.[String(address).toUpperCase()]), ask);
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
        && isLeft(was, record?.address, one) === off);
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
// last put off kept last; one with no name leaves them as they were.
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
    next[where] = { known, kind: String(ask?.wants ?? ""), visited: false, at,
        mark: markOf(ask) };
    return next;
}

// Those that still stand, given the daemon's want records by address: one
// whose session now asks something else is let go; one whose session says
// no want now is kept, since one starting again says its ask as it was.
function standing(was, records) {
    const next = {};
    for (const at of Object.keys(was ?? {})) {
        const now = records?.[at];
        if (now === undefined || same(entryOf(was[at]), now)) {
            next[at] = was[at];
        }
    }
    return next;
}

// The same once Joel has been to the session at `address`, `ask` what it
// stands on then, if anything: the one put off is from then that name
// alone, so what stands stays out and the next it raises needs him.
// Where he was there until `at`, in milliseconds, an ask begun after is
// none he saw, and the name he put off is kept. One been to already, or
// a session with none put off, changes nothing, and `was` itself is given
// back.
function visited(was, address, ask, at) {
    const where = String(address).toUpperCase();
    const entry = entryOf(was?.[where]);
    if (entry === null || entry.visited) {
        return was ?? {};
    }
    const seen = same(entry, ask) && !(Date.parse(String(ask?.since ?? "")) > at);
    const next = Object.assign({}, was);
    const known = seen ? String(ask.known) : entry.known;
    next[where] = { known, kind: entry.kind, visited: true, at: entry.at };
    return next;
}

// The addresses whose ask is put off and whose session he hasn't been to
// since, for what watches where he goes to ask of those alone.
function unvisited(was) {
    return Object.keys(was ?? {}).filter(at => entryOf(was[at])?.visited === false);
}

// What to ask the agents daemon now. It holds an ask put off for an hour
// (modules/agents/src/wants.rs) and past it served the session as needing
// him again: Agents' own row for it stood in alert and its orchestration
// counted it, while For You stayed quiet and no key was left to quiet it,
// the row he put off being gone (a review round's finding, 2026-12-07).
// So once the daemon says the ask he put off is put off no longer, the
// shell asks it to put that ask off again: his own ask, said again, and
// no word the daemon doesn't know. Only the ask of the very name he put
// off is asked for, and only until he has been to its session: one its
// session raised anew, and the one standing as he went there and left,
// which takes the name kept from then, show in Agents, which is the
// place that says what is so.
//
// `was` the asks he put off; `records` the daemon's want records by
// address; `asked` the names asked for and not yet said put off, by
// address. Gives `ask`, each { address, known } to ask not-now of, and
// `asked` as it stands after: one the daemon says is put off, or whose
// session asks something else or nothing, is forgotten, so its next
// letting go is asked of anew, and one the daemon refuses is asked once.
function again(was, records, asked) {
    const next = {};
    const ask = [];
    for (const address of Object.keys(was ?? {})) {
        const entry = entryOf(was[address]);
        const known = entry === null || entry.visited ? "" : entry.known;
        const one = records?.[address];
        const stands = one !== undefined && known !== "" && String(one.known ?? "") === known;
        if (stands && one.putOff !== true) {
            next[address] = known;
            if (asked?.[address] !== known) {
                ask.push({ address, known });
            }
        }
    }
    return { ask, asked: next };
}

// The names asked for without the one of `address` where it is `known`:
// an ask the daemon wasn't there to hear, as it isn't while it starts
// again at each switch, was asked of nothing, so it is held as asked no
// longer and is asked again once the daemon next says anything. Held as
// asked, it was never asked again, and Agents' row stood in alert with
// For You quiet until its session asked something else (a review
// round's finding, 2026-12-08).
function unheard(asked, address, known) {
    const upper = String(address ?? "").toUpperCase();
    const next = {};
    for (const at of Object.keys(asked ?? {})) {
        if (at !== upper || asked[at] !== String(known ?? "")) {
            next[at] = asked[at];
        }
    }
    return next;
}

// The asks put off as their file keeps them; anything else there, or a
// file that isn't one, is none.
function read(text) {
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
        const entry = entryOf(held[at]);
        if (entry !== null && at !== "__proto__") {
            next[at] = typeof held[at] === "string" ? held[at] : entry;
        }
    }
    return next;
}
