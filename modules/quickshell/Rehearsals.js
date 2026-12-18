// What the shell does with a rehearsal's want and with its session's row,
// for Sessions.qml and launcher/Agents.qml, the two that watch the agents
// daemon's wants. A rehearsal is a session its node started as one, to
// prove a road an ask takes, and what it asks is never the person's: the
// daemon keeps and answers it at home under a kind of its own, which no
// watch of the shell's asks for, and serves no `want` of it. Two roads
// could still bring one to him, and each is closed here.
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
// his row shows.
//
// Its own row in Agents stays, as any session's, and says it rehearses
// (DM2UB0's ruling, 2026-12-18): the daemon serves that row as needing him,
// so Agents.qml makes each served row through `rowed`, by what `laid` says
// of it, and nothing on it reads as waiting on him or answers its ask.
//
// Kept apart from Quickshell's types, so a case holds it in Qt's own engine
// (tests/rehearsals.qml, tests/rehearsal-rows.qml).
.pragma library
.import "SessionLines.js" as SessionLines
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
// those back in it with why, by address, laid as the lines of those out of
// reach are and by the same hand (SessionLines.js's addressLines), each
// still said.
function leftOff(addresses, shown) {
    return SessionLines.addressLines(
        "sessions: left off what waits on the person as a rehearsal's want, "
        + "its node and its own presence both saying so; back once the agents daemon serves "
        + "a want of it: ", addresses, shown);
}
function back(since, addresses, shown) {
    return SessionLines.addressLines(
        "sessions: back in what waits on the person, no longer left off as a "
        + `rehearsal's want, since ${since}: `, addresses, shown);
}

// The act a cell's row leads with where the agents daemon judges it asks him.
const ANSWER = "verb:agent:answer";
// What a cell's page's Standing part's key opens and ends with, the cell's
// address between them (the daemon's cell_page.rs).
const PAGE = "row:cell/";
const STANDING = ":standing";
// The room the daemon gives how a cell stands on its row's side, which the
// rehearsal's words take where the row served says nothing of needing him.
const KEPT = 2;

// The address of the cell whose standing a served row says, "" for a row
// that says none: a cell's own row by what it holds, wherever it is listed,
// and its page's Standing part by its key, never by its words.
function standsFor(row) {
    if (row?.kind === "cell") {
        return String(row.held?.address ?? "");
    }
    const key = String(row?.key ?? "");
    if (row?.kind !== "part" || !key.startsWith(PAGE) || !key.endsWith(STANDING)) {
        return "";
    }
    // An address holds neither mark, so a deeper place's part is no cell's.
    const address = key.slice(PAGE.length, key.length - STANDING.length);
    return address.includes("/") || address.includes(":") ? "" : address;
}

// What a served row's session lays as a rehearsal, or null for a row of no
// rehearsal's: the kind of its ask and whether it is parked. `heard` is
// what Sessions.qml says, and whether a session rehearses is its `rehearses`
// alone, the one Sessions.asks judges by, so a row and his list can't
// disagree. Rows are made by the hundred and a session is found by going
// through them all, so none is looked up while `any` says nobody rehearses.
function laid(row, heard) {
    const address = standsFor(row);
    if (address === "" || !heard.any()) {
        return null;
    }
    const session = heard.sessionAt(address);
    if (session === null || !heard.rehearses(session)) {
        return null;
    }
    return { kind: String(session.presence?.wants?.kind ?? ""),
        parked: heard.parked(session) === true };
}

// The hue of a rehearsal's row the daemon served in the alert's: a parked
// one's where its session is parked, the warning's where its side still
// warns, as of a session nearly full, and a live program's otherwise.
function unalarmed(side, parked) {
    if (parked) {
        return "muted";
    }
    return side.some(item => item?.hue === "warning") ? "warning" : "program";
}

// A served row as a rehearsal's (`lays`, as `laid` gives it), or the row
// itself where `lays` is null. The daemon serves an asking session's row as
// needing him until it knows a rehearsal, and such a row would have him
// answer what was never his: so the rehearsal's words (`worded`, by the
// kind of its ask) stand where the row said it needs him, in that item's place
// and room and in no hue, or lead the side where it said no such thing; the
// alert's hue gives way to a parked one's, a warning the side still bears
// or a live program's; his waiting mark to the agent's; and the act that
// answers it is left off, so Return is the next served, which goes to its
// session, and its drawer and foot name no answer. All else stays as
// served, what it asks included: the row is never hidden, and he may still
// type to it in its window.
function rowed(row, lays, worded) {
    if (lays === null || lays === undefined) {
        return row;
    }
    const served = Array.isArray(row.side) ? row.side : [];
    const at = served.findIndex(item => item?.hue === "alert");
    const words = { said: worded?.[lays.kind] ?? worded?.question ?? "",
        keep: at < 0 ? KEPT : served[at].keep ?? KEPT };
    const side = at < 0 ? [words].concat(served)
        : served.map((item, place) => place === at ? words : item);
    return Object.assign({}, row, {
        side,
        hue: row.hue === "alert" ? unalarmed(side, lays.parked) : row.hue,
        glyph: row.glyph === "waitsOnJoel" ? "agent" : row.glyph,
        acts: (row.acts ?? []).filter(act => act?.key !== ANSWER)
    });
}
