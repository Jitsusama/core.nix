// An answer of his that its session took nothing of, and the one bell
// of the ask that stands again for it. He answered, so he believes the
// ask ended; its session turned the answer back, at a move to another
// machine or for a reason of its own, and went on asking. That ask is
// the one he answered, said again, which the want bell keeps silent
// (WantRaisings.js's wantAgain), so a session stayed held on him with
// no sound and no notice (VV0WMB's ruling, 2026-12-17). It is told
// from an ask a start says again by its session's own word of his
// answer (the launcher's Agents.qml hears the receipt), never by its
// words or its age. It rings once for each answer of his turned back:
// a second answer to the same ask, turned back in its turn, is news
// after a new act of his and rings too, and one whose word comes
// late, no newer than an answer weighed on its row, rings for nothing
// (DM2UB0's word, 2026-12-18). What is kept is each such answer, by
// its row and when he gave it, in a file of the shell's own
// (Sessions.qml's turnRows), so a shell started again rings for none
// a second time.
//
// The agents daemon lets an answer go too, one it kept for a session
// that could not take it then: his yes grew old, the node refused it,
// or its session, handed it at last, turned it back. The ask is then
// served again as it was, saying when he answered and why the answer
// could not be given, at the very raising that went by the bell: as
// silent, and held on him the same. It rings once for each answer of
// his let go, and is told by the daemon's own word for the why's
// kind, never by its sentence (VV0WMB's ruling and DM2UB0's terms,
// 2026-12-17). A second answer to the same row, let go in its turn,
// rings too: it is news after a new act of his, which he believes
// given, and none comes without an answer of his before it (DM2UB0's
// word, 2026-12-18).
.pragma library
.import "SessionLines.js" as SessionLines
.import "Viewers.js" as Viewers
.import "WantRaisings.js" as WantRaisings

// How many answers turned back are kept waiting for their ask to stand
// again, the newest: one whose session asks no more never meets one.
const HEARD = 64;

// The answers turned back that wait for their ask (`turns`, by the
// want each was to, under its session's address) with one more: to
// the want `want` of the session at `address`, `word` holding the why
// its session gave, whether the launcher was open as it was heard,
// and so said it at its foot, and when he gave that answer (`at`).
// One more to a want that waits already is counted with it, under
// the newer word.
function heard(turns, address, want, word) {
    const name = WantRaisings.wantOf(address, { answers: { want } });
    if (name === "") {
        return turns ?? {};
    }
    const others = Object.keys(turns ?? {}).filter(one => one !== name);
    const next = {};
    for (const one of others.slice(Math.max(0, others.length - (HEARD - 1)))) {
        next[one] = turns[one];
    }
    next[name] = { why: String(word?.why ?? "").trim(), open: word?.open === true,
        at: String(word?.at ?? "").trim(), times: (turns?.[name]?.times ?? 0) + 1 };
    return next;
}

// The answer turned back that waits for `thing`, a thing the session at
// `address` asks, or null: one to its want, whatever raising it stands
// at now.
function turnOf(turns, address, thing) {
    const name = WantRaisings.wantOf(address, thing);
    return name === "" ? null : turns?.[name] ?? null;
}

// Those that wait, less the one that met `thing`.
function without(turns, address, thing) {
    const name = WantRaisings.wantOf(address, thing);
    const next = {};
    for (const one of Object.keys(turns ?? {}).filter(each => each !== name)) {
        next[one] = turns[one];
    }
    return next;
}

// The row a thing is on his list, as the file keeps it: its session,
// its want and when it began, so an ask raised anew under another
// start is another row (DM2UB0's term, 2026-12-17). "" where it names
// no want.
function rowOf(address, thing) {
    const name = WantRaisings.wantOf(address, thing);
    const since = String(thing?.since ?? "");
    return name === "" || since === "" ? name : `${name} ${since}`;
}

// The raisings the bell keeps (`raisings`) with `thing` marked as one
// the bell was asked for, rung, held or shown to him: its count, under
// its want. An ask raised anew as its session turns his answer back
// comes to the bell by itself, sometimes before the word of the
// answer does, and that one bell is the only one.
function asked(raisings, address, thing) {
    const want = WantRaisings.wantOf(address, thing);
    const raised = thing?.answers?.raised;
    if (raisings?.[want] === undefined || !Number.isFinite(raised)) {
        return raisings ?? {};
    }
    return Object.assign({}, raisings,
        { [want]: Object.assign({}, raisings[want], { asked: raised }) });
}

// Whether the bell was asked for this very raising of `thing` already.
function rangSince(raisings, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised)
        && raisings?.[WantRaisings.wantOf(address, thing)]?.asked === raised;
}

// The raisings with no ask of the session at `address` marked as one
// the bell was asked for: he was at that session, or answered
// something to it, which meets what the bell asked him before. Left
// marked, the ask he answered, standing again at the count it had
// because its session turned his answer back, read as rung for
// already and stayed silent.
function visited(raisings, address) {
    const whose = WantRaisings.addressed(address);
    const met = Object.keys(raisings ?? {}).filter(want => whose !== ""
        && want.startsWith(`${whose} `) && raisings[want].asked !== undefined);
    if (met.length === 0) {
        return raisings ?? {};
    }
    const next = Object.assign({}, raisings);
    for (const want of met) {
        const kept = {};
        for (const part of Object.keys(raisings[want]).filter(one => one !== "asked")) {
            kept[part] = raisings[want][part];
        }
        next[want] = kept;
    }
    return next;
}

// The kinds of why the daemon says an answer was let go for whose ask
// is the one he answered, standing again (its wants/kept/let_by.rs).
const LET_GO = ["aged", "node", "turned"];
// And those whose ask is another asking, or no session's: what it
// asks changed, it was raised anew, or its session ended. Each comes
// to the bell as any ask does, or to none.
const ASKED_ANEW = ["reworded", "raised", "ended"];

// The answer of his the daemon let go that `thing` stands again for,
// or null: when he gave it (`at`, as the daemon says the moment), why
// it could not be given, on one line, and the why's kind (`by`), ""
// where the daemon says none or a word that is none of these: a why
// it has no word for yet is his to hear of all the same. The daemon
// says these of the first thing a session asks alone.
function letGo(thing) {
    const at = thing?.answeredAt;
    const why = thing?.answerRefused;
    const timed = Number.isFinite(at) || (typeof at === "string" && at.trim() !== "");
    if (thing?.beside === true || !timed || typeof why !== "string") {
        return null;
    }
    const by = typeof thing.answerRefusedBy === "string" ? thing.answerRefusedBy.trim() : "";
    if (ASKED_ANEW.includes(by)) {
        return null;
    }
    return { at: String(at).trim(), why: why.replace(/\s+/g, " ").trim(),
        by: LET_GO.includes(by) ? by : "" };
}

// The name the file keeps an answer of his come back under, so each
// is weighed once through the shell's starts: the row of its ask and
// when he gave it. "" where either is not known.
function answerRow(row, at) {
    return row === "" || at === "" ? "" : `${row} ${at}`;
}

// That name for the answer the daemon let go that `thing` stands
// again for: "" for a thing that stands for none, or names no want.
function letRow(address, thing) {
    return answerRow(rowOf(address, thing), letGo(thing)?.at ?? "");
}

// The rows with each of `names` (answerRow's) kept as weighed.
function weighedAt(rows, names) {
    const next = Object.assign({}, rows);
    for (const name of names.filter(one => one !== "")) {
        next[name] = 1;
    }
    return next;
}

// When he gave an answer, as a number its moments are told apart by:
// the daemon's count of milliseconds, or the moment a written time
// names. No number for one that says neither, or nothing at all.
function moment(at) {
    const said = String(at ?? "").trim();
    const count = said === "" ? Number.NaN : Number(said);
    return Number.isFinite(count) ? count : Date.parse(said);
}

// Whether the answer he gave at `at`, come back on `row`, is newer
// than each one the file (`rows`) keeps as weighed on that row,
// whatever came of it and whichever told of it, its session's word or
// the daemon. One whose moment can't be read is taken as newer: he
// hears of an answer that could not be given sooner than he is left
// believing it was.
function answerNewer(rows, row, at) {
    const open = `${row} `;
    const gave = moment(at);
    return Object.keys(rows ?? {}).filter(name => name.startsWith(open))
        .every(name => !(gave <= moment(name.slice(open.length))));
}

// The name the file keeps beside its rows once a shell that weighs
// answers let go has heard the daemon: no row's, each of which opens
// with an address in capitals. The first shell to weigh them finds
// none, and whatever stands let go then rings for nothing: he met it,
// or it would ring a row for each at the update that brought this. A
// shell that finds the name rings once for one the file does not
// hold, which was let go while no shell stood (DM2UB0's term,
// 2026-12-17).
const BEGUN = "answers let go are weighed";

// Whether a shell before this one weighed them, as the file says.
function begun(rows) {
    return rows?.[BEGUN] === 1;
}

// The rows with each of `stood` (letRow's) kept as weighed and the
// file saying that a shell weighs them from here.
function begunWith(rows, stood) {
    return Object.assign(weighedAt(rows, stood), { [BEGUN]: 1 });
}

// The rows kept of what stands no more, as the bell's gone names are
// (WantRaisings.js's wantsKept), with what `standing` names and with
// the file's word that a shell weighs answers let go.
function rowsKept(rows, standing) {
    return WantRaisings.wantsKept(rows, standing.concat([BEGUN]));
}

// One turning back may be told twice: by its session's own word, which
// the launcher hears, and by the daemon, which lets the answer it kept
// go as `turned`. `pairs` holds, by row, how many tellings wait for
// their other: above nothing the session's words, below it the
// daemon's. With one more of `by` (1 a word, -1 the daemon's): whether
// it met the other that waited (`met`), and what waits after. Held in
// memory, so a shell started between the two counts that one twice.
function paired(pairs, row, by) {
    const waits = pairs?.[row] ?? 0;
    const met = row !== "" && (by > 0 ? waits < 0 : waits > 0);
    const next = {};
    for (const one of Object.keys(pairs ?? {}).filter(each => each !== row)) {
        next[one] = pairs[one];
    }
    if (row !== "" && waits + by !== 0) {
        next[row] = waits + by;
    }
    return { met, pairs: next };
}

// What becomes of an answer of his come back as its ask stands, one
// its session turned back (`turn`, its word) or one the daemon let go
// (no word): "older" where it is no newer than one weighed on its row
// before (`newer`), which came late and he has heard past, "rang"
// where the bell was asked for this raising already (`rang`), "foot"
// where the launcher was open and said it, "shown" where the window
// with his keys shows its session (`shows`, asked only then, being a
// file's read), and "bell" otherwise.
function weighed(newer, turn, rang, shows) {
    if (!newer) {
        return "older";
    }
    if (rang) {
        return "rang";
    }
    if (turn?.open === true) {
        return "foot";
    }
    return shows() ? "shown" : "bell";
}

// The names the file holds, as `text` says them: none for a file that
// says anything else, and no name whose mark is no whole number above
// nothing. A file of a shell before this one holds rows too, each
// with how many answers its session turned back; they are read by
// nothing and go as the gone names do.
function read(text) {
    let said = null;
    try {
        said = JSON.parse(text);
    } catch (_unread) {
        return {};
    }
    const rows = {};
    if (said === null || typeof said !== "object" || Array.isArray(said)) {
        return rows;
    }
    for (const row of Object.keys(said).filter(one => Number.isInteger(said[one])
        && said[one] > 0)) {
        rows[row] = said[row];
    }
    return rows;
}

// The journal's counts of them since the shell began, none yet: the
// answers turned back heard, the bells rung and held for either kind,
// those turned back that rang for nothing, being no newer than one
// weighed on their row or waiting with another for one ask, and of
// those the daemon let go, how many were weighed, how many said no
// kind, how many came again no newer than one weighed on their row
// and rang for nothing, and how many stood so as the shell began.
function none() {
    return { all: 0, rang: 0, held: 0, back: 0, gone: 0, kindless: 0, again: 0, stood: 0 };
}

// The counts with one more answer turned back heard.
function told(counts) {
    return Object.assign({}, counts, { all: counts.all + 1 });
}

// The counts once an ask met `times` of them and came to `what`
// (weighed): an older one, and each that waited beside the one
// weighed, rang for nothing.
function tallied(counts, what, times) {
    const later = what === "older" ? times : times - 1;
    return Object.assign({}, counts, { back: counts.back + Math.max(0, later) });
}

// The counts once the bell asked for one came to `bell` (SessionLines'
// wantBell, or "called"): rung, or held and so spent; "" is no sound
// set on this machine, and counts as neither.
function belled(counts, bell) {
    if (bell === "") {
        return counts;
    }
    return bell === "rung" ? Object.assign({}, counts, { rang: counts.rang + 1 })
        : Object.assign({}, counts, { held: counts.held + 1 });
}

// The counts once an answer the daemon let go for a why of kind `by`
// came to `what`: one a word of its session told already ("paired")
// is that turning back, counted then.
function letTallied(counts, what, by) {
    if (what === "paired") {
        return counts;
    }
    return Object.assign({}, counts, { gone: counts.gone + 1,
        kindless: counts.kindless + (by === "" ? 1 : 0),
        again: counts.again + (what === "older" ? 1 : 0) });
}

// The counts with `many` more that stood let go as the shell began.
function stoodSo(counts, many) {
    return many > 0 ? Object.assign({}, counts, { stood: counts.stood + many }) : counts;
}

// The journal's line of them, which is counted from it.
function countsSaid(counts) {
    return `sessions: answers turned back: ${counts.all}; rang: ${counts.rang}; `
        + `held and spent: ${counts.held}; turned back again: ${counts.back}; `
        + `let go: ${counts.gone}; no kind: ${counts.kindless}; `
        + `let go again: ${counts.again}; let go before the shell began: ${counts.stood}`;
}

// What the journal says of one come back that is no newer than one
// weighed on its row, in the same words whichever told of either: its
// session's word or the daemon (Y2YBTS's words, 2026-12-18).
const OLDER = "it is an older answer than one to that ask already come back, "
    + "so no want bell is asked";

// What the journal says came of one, by what it was weighed as.
const WEIGHED = {
    bell: "its ask stands again, so the want bell is asked for it once",
    older: OLDER,
    rang: "its ask, raised anew, came to the want bell by itself, so no second is asked",
    foot: "the launcher, open then, said so at its foot, so no want bell is asked",
    shown: "the window with his keys shows it, so no want bell is asked",
    paired: "the agents daemon, letting it go, said so before, so nothing more is asked",
};

// And of one the daemon let go.
const LET_WEIGHED = {
    bell: WEIGHED.bell,
    older: OLDER,
    shown: WEIGHED.shown,
    paired: "its session's own word of it came before, so nothing more is asked",
};

// The journal's line of one answer turned back as its ask stands,
// `thing` of the session at `address`, so each is read with what
// came of it.
function weighedSaid(address, thing, shown, what) {
    const kind = (thing?.wants ?? "") === "" ? null : thing.wants;
    return `sessions: an answer of his to ${Viewers.idSaid(address, shown)} `
        + `(${SessionLines.wantSaid(kind, shown)}) was turned back by its session: `
        + (WEIGHED[what] ?? WEIGHED.bell);
}

// The journal's line of one answer the daemon let go as its ask
// stands, `thing` of the session at `address`, with the why's kind
// as the daemon words it.
function letSaid(address, thing, shown, what) {
    const kind = (thing?.wants ?? "") === "" ? null : thing.wants;
    const by = letGo(thing)?.by ?? "";
    return `sessions: an answer of his to ${Viewers.idSaid(address, shown)} `
        + `(${SessionLines.wantSaid(kind, shown)}) was let go by the agents daemon `
        + `(${by === "" ? "no kind" : by}): ${LET_WEIGHED[what] ?? LET_WEIGHED.bell}`;
}

// What the notice of an ask whose answer the daemon let go says
// beneath its summary, in the shell's words (`said`): that it is back
// and why his answer could not be given, as the daemon says it.
function letCardSaid(said, why) {
    const gave = String(why ?? "").trim();
    return gave === "" ? String(said?.askLetGo ?? "")
        : String(said?.askLetGoBecause ?? "").replace("{why}", () => gave);
}

// What the notice of such an ask says beneath its summary, in the
// shell's words (`said`): that it is back, and the why its session
// gave where it gave one, whole and as it said it.
function cardSaid(said, why) {
    const gave = String(why ?? "").trim();
    return gave === "" ? String(said?.askBack ?? "")
        : String(said?.askBackBecause ?? "").replace("{why}", () => gave);
}

// An answer the daemon keeps, neither turned back nor let go, leaves
// its ask out of those waiting on him until its session takes it,
// which the shell is told by a watch of its own (Sessions.qml's
// answersHeld). This is the journal's line of that watch refused, as
// a daemon from before the record refuses it: from then no ask is
// left out for being answered, and nothing else would say why one
// stood again as its machine came back. `answer` is what the watch
// was told, and the line is "" for any telling but a refusal; the
// daemon's own words are said quoted, its code where it gives none.
// The watch is sent once a connection, so it is said once. Its
// opening, to the first comma, is kept whole on one line here, so
// what reads the journal for it can be given those words as they
// stand.
function answersHeldUnwatched(answer, shown) {
    const error = answer?.id === "all" ? answer.error : undefined;
    if (error === undefined || error === null) {
        return "";
    }
    return "sessions: the agents daemon refused the watch of the asks it holds an answer to"
        + ", so until a daemon that serves it starts, an ask the person answered may wait "
        + "on them again while its session has yet to take the answer: "
        + Viewers.wordsSaid(String(error.message || error.code || ""), shown);
}
