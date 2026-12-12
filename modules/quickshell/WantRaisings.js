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

// Whether a thing asked came up from beneath an ask heard before it;
// `heard` is the raisings heard of each want (wantHeard). The
// harness says the topmost ask of a want, so an ask answered gives the
// want back to the one beneath it, which the daemon serves under that
// ask's own name (modules/agents's wants.rs). He has just answered
// there, and a pile of asks he works through would ring once for each
// as it came up, where it rang once while they shared a name. One that
// says no count, as an older harness's, is none from beneath.
function wantBeneath(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.newest > raised;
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
// is heard too.
function wantHeard(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    const was = heard?.[want];
    if (want === "" || !Number.isFinite(raised) || was?.newest >= raised) {
        return heard ?? {};
    }
    return Object.assign({}, heard, { [want]: { first: was?.first ?? raised, newest: raised } });
}

// What a raising is told by beside the daemon's name for its ask: its
// session, its want and its count, "" where it says no count or names
// no want. The daemon's name for an ask has changed with the daemon,
// and a shell kept up beside one started again, as at every switch,
// rang once more for each ask standing under a name it had not told (a
// council, 2026-12-12). A raising is one ask whatever it is named.
function wantTold(address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    return want === "" || !Number.isFinite(raised) ? "" : `${want} raised:${raised}`;
}
