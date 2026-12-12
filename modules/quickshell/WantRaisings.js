// Which raising of its want a thing a session asks Joel is, against the
// raisings the bell has heard (Sessions.qml keeps them, the first heard
// of each want and the newest). It hears every thing a session's record
// asks, whether it rings here or not, and what is heard and what rings
// come in no set order, so no answer here leans on which came first.
// The harness keeps every ask of a kind under one want and
// counts each raising on across its session's every want, from the
// clock at each start (`answers.raised`, its internal/session/wants.ts),
// so a later raising always counts higher. An ask said anew in place
// keeps its count, and wants made anew after a park say again only what
// offers no answers, which says no count (its internal/session's
// wants.ts and kept-wants.ts, read at 659a251e), so no ask that
// stands is counted a second time. The places cases hold each answer
// here.
.pragma library

// The want a thing a session asks is one ask of, as the harness names
// one (`answers.want`, its kind and when it began, served with what the
// ask offers), under its session's address in capitals: "" where it
// offers nothing and so names none.
function wantOf(address, thing) {
    const want = String(thing?.answers?.want ?? "");
    return want === "" ? "" : `${String(address).toUpperCase()} ${want}`;
}

// The want an ask that offers no answers is the topmost of, named as
// the daemon names one for an ask that does (its wants.rs's `want_id`:
// the kind and the start to the millisecond), under its session's
// address in capitals: "" where it says no kind or no time one can
// read.
function wantUncounted(address, thing) {
    const kind = String(thing?.wants ?? "");
    const since = Date.parse(String(thing?.since ?? ""));
    return kind === "" || !Number.isFinite(since) ? ""
        : `${String(address).toUpperCase()} ${kind}@${new Date(since).toISOString()}`;
}

// Whether a thing asked came up from beneath an ask that went by the
// bell before it; `heard` is the raisings kept of each want (wantHeard
// and wantBelled). The harness says the topmost ask of a want, so an
// ask answered gives the want back to the one beneath it, which the
// daemon serves under that ask's own name (modules/agents's wants.rs).
// He has just answered there, and a pile of asks he works through
// would ring once for each as it came up, where it rang once while
// they shared a name. One that says no count, as an older harness's,
// is none from beneath. Asked of what went by the bell and never of
// what was only heard: an ask raised over this one that never rang
// here, being put off or out of reach, and then went, left this one
// read as answered there, silent on a session nothing had sounded
// for (a council, 2026-12-12).
function wantBeneath(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.told > raised;
}

// Whether a thing asked was raised over one heard here: the first
// raising heard of its want counts lower (wantHeard), so this one came
// after the shell first heard that want, whenever the want itself
// began. Every ask of a want bears the want's stamp, so one raised over
// a want older than the shell read as having stood before it, rang for
// nothing and left no line (a council, 2026-12-12). Asked of the first
// heard and never the newest, which is this ask's own once it is heard.
function wantOver(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.first < raised;
}

// The first raising heard of each want and the newest, once this thing
// is heard too. An ask that offers no answers counts nothing, yet it
// is the topmost of its want: heard before any count of that want, it
// is kept as a floor beneath every count (-1), so a question with
// choices raised over a kept question from before the shell is raised
// over one heard and rings. Unheard, that ask was the first heard of
// its want, read as having stood before the shell, and rang for
// nothing with no line (a council, 2026-12-12).
function wantHeard(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    const was = heard?.[want];
    if (want === "") {
        const floor = wantUncounted(address, thing);
        return floor === "" || heard?.[floor] !== undefined ? heard ?? {}
            : Object.assign({}, heard, { [floor]: { first: -1, newest: -1 } });
    }
    if (!Number.isFinite(raised) || was?.newest >= raised) {
        return heard ?? {};
    }
    return Object.assign({}, heard,
        { [want]: Object.assign({}, was, { first: was?.first ?? raised, newest: raised }) });
}

// The raisings kept of each want once this thing has gone by the bell,
// rung or not: the highest raising of its want that did (`told`),
// which from beneath is asked of (wantBeneath), kept beside what was
// heard of it.
function wantBelled(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    const was = wantHeard(heard, address, thing);
    if (want === "" || !Number.isFinite(raised) || was[want]?.told >= raised) {
        return was;
    }
    return Object.assign({}, was, { [want]: Object.assign({}, was[want], { told: raised }) });
}

// What a raising is told by beside the daemon's name for its ask: its
// session, its want and its count, "" where it says no count or names
// no want. The daemon's name for an ask has changed with the daemon,
// and a shell kept up beside one started again, as at every switch,
// rang once more for each ask standing under a name it had not told (a
// council, 2026-12-12). A raising is one ask whatever it is named, and
// whatever it says: one worded anew at the raising it had rings for
// nothing, by design. The harness says an ask anew in place under the
// count it had and counts no standing ask twice (the file's head), and
// the daemon holds an answer to the want and the count, never to the
// words (its wants.rs's answer_of), so the bell is no looser than
// the answer.
function wantTold(address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    return want === "" || !Number.isFinite(raised) ? "" : `${want} raised:${raised}`;
}

// What the ask the bell last rang for is kept by: its raising, and the
// daemon's name for it where it says no count. Kept by the name alone,
// the notice of an ask that rang was taken back as the daemon named it
// anew, the ask standing and he not yet at its window, and never said
// again (a council, 2026-12-12).
function wantRung(address, thing) {
    const raising = wantTold(address, thing);
    return raising === "" ? String(thing?.known ?? "") : raising;
}
