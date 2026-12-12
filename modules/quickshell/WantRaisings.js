// Which raising of its want a thing a session asks Joel is, against the
// raisings the bell has heard (Sessions.qml keeps them, the newest of
// each want). The harness keeps every ask of a kind under one want and
// counts each raising on across its session's every want, from the
// clock at each start (`answers.raised`, its internal/session/wants.ts),
// so a later raising always counts higher. The places cases hold each
// answer here.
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
// `heard` is the newest raising heard of each want (wantHeard). The
// harness says the topmost ask of a want, so an ask answered gives the
// want back to the one beneath it, which the daemon serves under that
// ask's own name (modules/agents's wants.rs). He has just answered
// there, and a pile of asks he works through would ring once for each
// as it came up, where it rang once while they shared a name. One that
// says no count, as an older harness's, is none from beneath.
function wantBeneath(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)] > raised;
}

// Whether a thing asked was raised over one heard here: a raising of
// its want that counts lower was heard (wantHeard), so this one came
// after the shell first heard that want, whenever the want itself
// began. Every ask of a want bears the want's stamp, so one raised over
// a want older than the shell read as having stood before it, rang for
// nothing and left no line (a council, 2026-12-12).
function wantOver(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)] < raised;
}

// The newest raising heard of each want, once this thing is heard too.
function wantHeard(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    if (want === "" || !Number.isFinite(raised) || heard?.[want] >= raised) {
        return heard ?? {};
    }
    return Object.assign({}, heard, { [want]: raised });
}
