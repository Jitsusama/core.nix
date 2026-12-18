// What the shell does with a rehearsal's want, for Sessions.qml and
// launcher/Agents.qml, the two that watch the agents daemon's wants. A
// rehearsal is a session its node started as one, to prove a road an ask
// takes, and what it asks is never the person's: the daemon keeps and
// answers it at home under a kind of its own, which no watch of the shell's
// asks for, and serves no `want` of it. Two roads could still bring one to
// him, and each is closed here.
//
// A `want` bearing the mark, served by a fault of the daemon's, is turned
// away as Daemon.qml takes it (turnedAway), so nothing that reads what's
// held meets it, and the journal says so once an ask (said): the risk the
// guard itself brings is a real ask wrongly marked, which that line finds.
//
// What waits on him is read from each session's presence, not from the
// daemon's wants, so a rehearsal's ask is left out there too (leftOut): only
// where its node's record and its presence's want both say rehearsal, since
// no one word may hide an ask, it is a question or a blocked run, the only
// things a rehearsal lays, and the daemon serves no want of it. The daemon
// judges a session whole and serves a `want` wherever it finds it no
// rehearsal, so the shell judges nothing itself: where a want is served,
// his row shows. Kept apart from Quickshell's types, so a case holds it in
// Qt's own engine (tests/rehearsals.qml).
.pragma library
.import "Viewers.js" as Viewers

// The kinds of want a rehearsal lays, as its harness marks them: what it
// asks in words and a run that ended blocked. A yes or a secret is refused
// it as it's laid, so one of those bearing the mark is no rehearsal's.
const LAID = ["question", "blocked"];

// Whether a record the agents daemon served is a want bearing a rehearsal's
// mark, which the shell holds nowhere: the mark is the record's own, at its
// top level, written only where true.
function turnedAway(record) {
    return record?.kind === "want" && record.rehearsal === true;
}

// Whether a session, as Sessions.qml lists one, is marked a rehearsal asking
// as one: by its node's record and by its presence's want, both.
function marked(session) {
    const wants = session?.presence?.wants;
    return session?.rehearsal === true && wants?.rehearsal === true
        && LAID.includes(wants.kind);
}

// Whether what a session asks is left off what waits on the person, as a
// rehearsal's want: marked so, and `served`, the daemon's want of its
// address, is none.
function leftOut(session, served) {
    return marked(session) && (served === undefined || served === null);
}

// Why a session left off so, and still asking, is back in what waits on
// him: the daemon serves a want of it, its node says it no rehearsal, or
// its presence's want bears the mark no more.
function backSince(session, served) {
    if (served !== undefined && served !== null) {
        return "the agents daemon now serves a want of it";
    }
    return session?.rehearsal === true ? "its presence's want no longer bears the mark"
        : "its node no longer says it a rehearsal";
}

// The name of the ask each key's line was last said of, with no prototype,
// so a key named as something every object has is a key of its own. One
// library serves every file that imports it, so both watches say an ask
// once between them.
const saidOf = Object.create(null);

// The journal's line of a want turned away, or "" where it was said of this
// ask already: once an ask, by the daemon's name of it (`known`), so a
// marked want said again at every change floods nothing, and a later ask of
// the same session is said anew. The address and the name are said through
// Viewers.js, as words from outside are.
function said(record, shown) {
    const key = String(record?.key ?? "");
    const known = String(record?.known ?? "");
    if (saidOf[key] === known) {
        return "";
    }
    saidOf[key] = known;
    return `sessions: kept a want of ${Viewers.idSaid(String(record?.address ?? ""), shown)} `
        + `(${Viewers.wordsSaid(known, shown)}) off the person's lists, bell and counts: the `
        + "agents daemon served it as a want bearing a rehearsal's mark, and a rehearsal's "
        + "want is never the person's; a real ask so marked is answered in its session's "
        + "window";
}

// The sessions left off what waits on the person as a rehearsal's want, and
// those back in it with why, by address, twenty a line as the lines of
// those out of reach are (SessionLines.js's leftOff), each still said.
const ADDRESSES_SAID = 20;
function addressLines(saying, addresses, shown) {
    const lines = [];
    for (let first = 0; first < addresses.length; first += ADDRESSES_SAID) {
        lines.push(addresses.slice(first, first + ADDRESSES_SAID)
            .map(address => Viewers.idSaid(address, shown)).join(" "));
    }
    return lines.map((line, at) => `${saying}${line}`
        + (lines.length > 1 ? ` (${at + 1} of ${lines.length})` : ""));
}
function leftOff(addresses, shown) {
    return addressLines("sessions: left off what waits on the person as a rehearsal's want, "
        + "its node and its own presence both saying so; back once the agents daemon serves "
        + "a want of it: ", addresses, shown);
}
function back(since, addresses, shown) {
    return addressLines("sessions: back in what waits on the person, no longer left off as a "
        + `rehearsal's want, since ${since}: `, addresses, shown);
}
