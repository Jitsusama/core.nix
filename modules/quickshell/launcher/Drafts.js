.pragma library

// Joel's words in a talk's field, kept until they've reached whoever he
// sent them to, so a shell started again, as a switch does, gives back
// what he was typing (Joel, 2026-11-12 16:00: "had it disappear through a
// quickshell switch losing what i was typing"; QCXZEB, e23364f8). Each is
// kept by the address it goes to: `drafts` holds what's still being
// typed, with its caret, and `sending` what Return sent, which stays until
// its talk says it was delivered, never cleared on Return itself, since a
// switch between Return and delivery would lose it otherwise. Launcher.qml
// keeps the state and writes it (Drafts.qml); these say what it becomes.
//
// Words kept for a session this machine only hears of (HeardOf.js) have no
// field to come back to while it stays far, so nothing ages them out: `far`
// names the machine each such address lives on, laid as words are held for
// one that reads far (livesFar) and kept until none are, whatever its
// session reads by then, and an address it names is given back and read
// however old its words are. They go only as he sends them, once it can be
// typed to again, or lets them go himself (letGo), his copy of one leaving
// it kept (DM2UB0's ruling, 2026-12-18).
//
// Those words hang on their session's row, which marks them and whose page
// reads them. A row goes, as its session ends or its machine does, and the
// words stay: so `titles` keeps the title each such row last gave, and
// `gone` names each address named far that no row holds (rowsGone), for the
// launcher to stand them on a row of their own, read and let go there as on
// its page (standing), and to say once that they came to stand so (cameGone).
// A row that comes back holds them again.

// How long a draft is given back for, so one left a week ago doesn't
// come back to a field asking something else.
const daysKept = 7;
const keptFor = daysKept * 24 * 60 * 60 * 1000;

function empty() {
    return { drafts: {}, sending: {}, far: {}, titles: {}, gone: {} };
}

// The most letters of a session's title that are kept: a title is its session's
// word, and names a row.
const TITLE_MOST = 120;

// A state of these `drafts` and `sending` with what `state` keeps beside its words:
// the machine each address named far lives on, the title its row last gave, and
// which of them no row holds.
function beside(state, drafts, sending) {
    return { drafts, sending, far: state.far ?? {}, titles: state.titles ?? {},
        gone: state.gone ?? {} };
}

// Whether words kept under `key` since `at` are still given back: those under a
// week old, and those of an address `far` names, however old.
function fresh(far, key, at, now) {
    return now - at < keptFor || typeof far?.[key] === "string";
}

// What a field shows as it opens for an address: what was being typed,
// else the newest words sent and not yet delivered, the caret at their
// end; or nothing, for either kept a week or longer.
function kept(state, key, now) {
    const draft = state.drafts[key];
    if (draft && fresh(state.far, key, draft.at, now)) {
        return { text: draft.text, caret: Math.min(draft.caret, draft.text.length) };
    }
    const waiting = (state.sending[key] ?? [])
        .filter(one => fresh(state.far, key, one.at, now));
    const newest = waiting.length > 0 ? waiting[waiting.length - 1] : null;
    return newest ? { text: newest.text, caret: newest.text.length } : { text: "", caret: 0 };
}

// The state once the field for `key` reads `field.text`, its caret at
// `field.caret`: emptied, the draft goes, as nothing's left to keep.
function typed(state, key, field, now) {
    const drafts = Object.assign({}, state.drafts);
    if (field.text === "") {
        delete drafts[key];
    } else {
        drafts[key] = { text: field.text, caret: field.caret, at: now };
    }
    return beside(state, drafts, state.sending);
}

// The state once Return sent `text` to `key`: the draft becomes words
// waiting to be delivered.
function sent(state, key, text, now) {
    const drafts = Object.assign({}, state.drafts);
    delete drafts[key];
    const sending = Object.assign({}, state.sending);
    sending[key] = (sending[key] ?? []).concat([{ text: text.trim(), at: now }]);
    return beside(state, drafts, sending);
}

// The state once words Return sent to `key` went nowhere and are laid back in
// the field as it read, `field.text` with its caret at `field.caret`: they are
// what's being typed again, and wait on no talk, which would never come to say
// they were delivered. Only the newest words waiting that are the field's own
// go; any sent before them wait on. As words for a session this machine only
// hears of are laid back (HeardOf.js).
function gaveBack(state, key, field, now) {
    const waiting = state.sending[key] ?? [];
    const at = waiting.map(one => one.text).lastIndexOf(field.text.trim());
    const sending = Object.assign({}, state.sending);
    if (at !== -1) {
        sending[key] = waiting.filter((_one, index) => index !== at);
    }
    if ((sending[key] ?? []).length === 0) {
        delete sending[key];
    }
    return typed(beside(state, state.drafts, sending), key, field, now);
}

// The state once a talk's `words` to `key` were refused by its session's node,
// which came to live where no words reach it (HeardOf.js): they are what's being
// typed again, whole, their caret at their end, where nothing else is being typed
// to it, and stay sent and not delivered under what he has typed since, which is
// never written over. Words kept nowhere before are kept so too.
function refused(state, key, words, now) {
    const text = String(words).trim();
    if (!(key in state.drafts)) {
        return gaveBack(state, key, { text, caret: text.length }, now);
    }
    const waits = (state.sending[key] ?? []).some(one => one.text === text);
    return waits ? state : saidBeside(state, key, text, now);
}

// The state once `text` was sent to `key` from a row that is no field of its own,
// as Disk's talk row is: words waiting to be delivered, as a field's are, and what
// is being typed to it left as it is.
function saidBeside(state, key, text, now) {
    const sending = Object.assign({}, state.sending,
        { [key]: (state.sending[key] ?? []).concat([{ text: text.trim(), at: now }]) });
    return beside(state, state.drafts, sending);
}

// The words kept for `key`, each piece whole: what's being typed, first, then
// those sent and not delivered, newest first.
function held(state, key) {
    const draft = state.drafts[key];
    return (draft ? [draft.text] : [])
        .concat((state.sending[key] ?? []).map(one => one.text).reverse());
}

// The state once he let go of every word kept for `key`, by his own key: none is
// being typed to it or waits, and nothing is kept for it as far, its title and
// that it stood with no row among that.
function letGo(state, key) {
    const without = map => {
        const left = Object.assign({}, map);
        delete left[key];
        return left;
    };
    return { drafts: without(state.drafts), sending: without(state.sending),
        far: without(state.far ?? {}), titles: without(state.titles ?? {}),
        gone: without(state.gone ?? {}) };
}

// A session's title as it is kept: on one line, its controls each a space, and no
// longer than a row's name runs. Asked by each letter's number, since Qt's engine
// reads no class of controls in a pattern (HeardOf.js's controls).
const SPACE = 0x20;
const DELETE = 0x7f;
const CONTROLS_END = 0x9f;
function titleKept(title) {
    const plain = one => {
        const code = one.codePointAt(0);
        return code < SPACE || (code >= DELETE && code <= CONTROLS_END) ? " " : one;
    };
    return Array.from(String(title ?? ""), plain).join("").replace(/ +/gu, " ").trim()
        .slice(0, TITLE_MOST);
}

// Whether two maps of texts by address say the same.
function alike(one, other) {
    return Object.keys(one).length === Object.keys(other).length
        && Object.keys(one).every(key => one[key] === other[key]);
}

// The state as the sessions' rows stand, `lives` giving the machine the session at
// an address lives on where this machine only hears of it, else "": each address
// words are kept for that reads far is named in `far` with its machine, and one
// named there stays until no words are kept for it, though its session reads near
// again or has no row. Each so named keeps the title its row gives, as `titled`
// says it, "" where its row gives none, which leaves the one kept; and only one so
// named is kept as standing with no row. The same state, unchanged, where nothing
// moved.
function livesFar(state, lives, titled) {
    const before = state.far ?? {};
    const far = {};
    const titles = {};
    const gone = {};
    const keys = Object.keys(state.drafts).concat(Object.keys(state.sending));
    for (const key of keys) {
        const on = String(lives(key) ?? "") || before[key];
        if (typeof on !== "string" || on === "") {
            continue;
        }
        far[key] = on;
        const title = titleKept(titled ? titled(key) : "") || state.titles?.[key];
        if (typeof title === "string" && title !== "") {
            titles[key] = title;
        }
        if (state.gone?.[key] === true) {
            gone[key] = true;
        }
    }
    const same = state.far && state.titles && state.gone && alike(far, before)
        && alike(titles, state.titles) && alike(gone, state.gone);
    return same ? state : { drafts: state.drafts, sending: state.sending, far, titles, gone };
}

// The state as the sessions' rows stand once they have been heard, `listed` saying
// whether a row holds the session at an address: each address named far that words
// are kept for and no row holds is named in `gone`, and one a row holds again is
// named there no more, its words read on its page again. A session whose machine is
// out of reach while its row stands is held by that row, and is not gone. The same
// state, unchanged, where nothing moved.
function rowsGone(state, listed) {
    const before = state.gone ?? {};
    const gone = {};
    for (const key of Object.keys(state.far ?? {})) {
        if (held(state, key).length > 0 && !listed(key)) {
            gone[key] = true;
        }
    }
    return state.gone && alike(gone, before) ? state
        : Object.assign(beside(state, state.drafts, state.sending), { gone });
}

// The addresses `after` names as standing with no row that `before` didn't: each
// came to stand so between them, and is said once for it.
function cameGone(before, after) {
    return Object.keys(after.gone ?? {}).filter(key => before.gone?.[key] !== true);
}

// The words that stand with no row, for each address they were kept for: its
// `machine`, the `title` its row last gave, "" where it gave none, and each of its
// `pieces` whole, as its page read them (held).
function standing(state) {
    return Object.keys(state.gone ?? {})
        .map(key => ({ address: key, machine: String(state.far?.[key] ?? ""),
            title: String(state.titles?.[key] ?? ""), pieces: held(state, key) }))
        .filter(one => one.pieces.length > 0);
}

// The state once the talks say what reached each address (Orchestrators'
// talks, by address in upper case, each { words, stage }): words sent
// that a talk delivered, or anything after delivery, go. A talk that
// failed leaves them kept. The same state, unchanged, when none went, so
// nothing is written for it.
function settled(state, talks) {
    let changed = false;
    const sending = {};
    for (const key of Object.keys(state.sending)) {
        const heard = (talks[key.toUpperCase()] ?? [])
            .filter(talk => talk.stage !== "" && talk.stage !== "failed")
            .map(talk => String(talk.words ?? "").trim());
        const waiting = state.sending[key].filter(one => !heard.includes(one.text));
        changed = changed || waiting.length !== state.sending[key].length;
        if (waiting.length > 0) {
            sending[key] = waiting;
        }
    }
    return changed ? beside(state, state.drafts, sending) : state;
}

// The keys of the drafts written in `text` that are a week old or older, which read
// leaves out: what one of them kept is gone with it, so whoever must say that reads
// them here (Drafts.qml), and none for a file that's missing or isn't one written here.
function agedOut(text, now) {
    let written = null;
    try {
        written = JSON.parse(text || "{}");
    } catch (_error) {
        return [];
    }
    return Object.entries(written?.drafts ?? {})
        .filter(([key, draft]) => typeof draft?.text === "string"
            && !fresh(written?.far, key, Number(draft.at), now))
        .map(([key]) => key);
}

// The state from what was written, keeping only what's under a week old and
// what is kept for an address `far` names, however old; none for a file
// that's missing or isn't one written here.
function read(text, now) {
    let written = null;
    try {
        written = JSON.parse(text || "{}");
    } catch (_error) {
        return empty();
    }
    const state = empty();
    const far = written?.far;
    for (const [key, draft] of Object.entries(written?.drafts ?? {})) {
        if (typeof draft?.text === "string" && fresh(far, key, Number(draft.at), now)) {
            state.drafts[key] = { text: draft.text, caret: Number(draft.caret) || 0,
                at: Number(draft.at) };
        }
    }
    for (const [key, words] of Object.entries(written?.sending ?? {})) {
        const waiting = (Array.isArray(words) ? words : []).filter(one =>
            typeof one?.text === "string" && fresh(far, key, Number(one.at), now));
        if (waiting.length > 0) {
            state.sending[key] = waiting;
        }
    }
    // Only an address words are still kept for stays named as far, and only one
    // named far keeps a title or stands with no row.
    const map = said => (typeof said === "object" && said ? said : {});
    return livesFar(Object.assign(state, { far: map(far), titles: map(written?.titles),
        gone: map(written?.gone) }), () => "");
}
