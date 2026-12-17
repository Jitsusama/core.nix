// An answer of his that its session took nothing of, and the one bell
// of the ask that stands again for it. He answered, so he believes the
// ask ended; its session turned the answer back, at a move to another
// machine or for a reason of its own, and went on asking. That ask is
// the one he answered, said again, which the want bell keeps silent
// (WantRaisings.js's wantAgain), so a session stayed held on him with
// no sound and no notice (VV0WMB's ruling, 2026-12-17). It is told
// from an ask a start says again by its session's own word of his
// answer (the launcher's Agents.qml hears the receipt), never by its
// words or its age. It rings once, for the first answer turned back
// of that ask alone: a second is a fault to cure, counted and not
// rung. What is kept of each such ask is its row, in a file of the
// shell's own (Sessions.qml's turnRows), so a shell started again
// rings for none a second time.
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
// its session gave and whether the launcher was open as it was heard,
// and so said it at its foot. One more to a want that waits already
// is counted with it, under the newer word.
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
        times: (turns?.[name]?.times ?? 0) + 1 };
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

// What becomes of an answer turned back (`turn`) as its ask stands:
// "twice" where its row met one before (`times`, the file's count),
// "rang" where the bell was asked for this raising already (`rang`),
// "foot" where the launcher was open and said it, "shown" where the
// window with his keys shows its session (`shows`, asked only then,
// being a file's read), and "bell" otherwise.
function weighed(times, turn, rang, shows) {
    if (times > 0) {
        return "twice";
    }
    if (rang) {
        return "rang";
    }
    if (turn?.open === true) {
        return "foot";
    }
    return shows() ? "shown" : "bell";
}

// The rows the file holds, each with how many answers its session
// turned back, as `text` says them: none for a file that says anything
// else, and no row whose count is no whole number above nothing.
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

// The rows with `by` more answers turned back on `row`.
function again(rows, row, by) {
    return row === "" ? rows ?? {}
        : Object.assign({}, rows, { [row]: (rows?.[row] ?? 0) + by });
}

// The journal's four counts of them since the shell began, none yet.
function none() {
    return { all: 0, rang: 0, held: 0, twice: 0 };
}

// The counts with one more answer turned back heard.
function told(counts) {
    return Object.assign({}, counts, { all: counts.all + 1 });
}

// The counts once an ask met `times` of them and came to `what`
// (weighed): each past the first of its row is one turned back twice.
function tallied(counts, what, times) {
    const later = what === "twice" ? times : times - 1;
    return Object.assign({}, counts, { twice: counts.twice + Math.max(0, later) });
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

// The journal's line of the four, which is counted from it.
function countsSaid(counts) {
    return `sessions: answers turned back: ${counts.all}; rang: ${counts.rang}; `
        + `held and spent: ${counts.held}; turned back twice: ${counts.twice}`;
}

// What the journal says came of one, by what it was weighed as.
const WEIGHED = {
    bell: "its ask stands again, so the want bell is asked for it once",
    twice: "not the first answer to that ask it turned back, so no want bell is asked",
    rang: "its ask, raised anew, came to the want bell by itself, so no second is asked",
    foot: "the launcher, open then, said so at its foot, so no want bell is asked",
    shown: "the window with his keys shows it, so no want bell is asked",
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

// What the notice of such an ask says beneath its summary, in the
// shell's words (`said`): that it is back, and the why its session
// gave where it gave one, whole and as it said it.
function cardSaid(said, why) {
    const gave = String(why ?? "").trim();
    return gave === "" ? String(said?.askBack ?? "")
        : String(said?.askBackBecause ?? "").replace("{why}", () => gave);
}
