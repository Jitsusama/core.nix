// The session work's journal lines that carry a word from outside the
// shell, each built whole here, so the places cases hold the very line
// Sessions.qml says rather than only the builders it calls. A word from a
// presence, a hand-over, a give-up or a file is said through Viewers.js,
// so no line end or hidden mark in it can forge a line of its own, and no
// id is bare past what's shown.
.pragma library
.import "Viewers.js" as Viewers

// A realm file naming no realm, which starts every session unheld.
function realmUnnamed(realm, shown) {
    return `sessions: the realm file says ${Viewers.wordsSaid(realm, shown)}, `
        + "which names no realm, so sessions start unheld";
}

// A handed-over session whose folder is gone, the folder quoted whole up
// to `folderShown`.
function folderGone(id, cwd, shown, folderShown) {
    return `sessions: ${Viewers.idSaid(id, shown)} not reopened, `
        + `since its folder, ${Viewers.wordsSaid(cwd, folderShown)}, is gone`;
}

// A hosted session reopened since the host its presence names doesn't
// list it.
function presenceStale(id, host, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)}'s hosted presence is stale, `
        + `since ${Viewers.idSaid(host, shown)} doesn't list it, so it's reopened`;
}

// A viewer's give-up with a cause the shell doesn't know.
function causeUnknown(named, cause, shown) {
    return `sessions: ${Viewers.idSaid(named, shown)}'s give-up gave a cause it doesn't `
        + `know, ${Viewers.wordsSaid(cause, shown)}, so it's taken as untaken`;
}

// A viewer's give-up heard a second time with no cause.
function causeHeardAgain(named, shown) {
    return `sessions: ${Viewers.idSaid(named, shown)}'s give-up heard again without its `
        + "cause, taken once";
}

// The sessions left off what waits on Joel as they go out of his reach,
// or back on as they come into it, by address.
function leftOff(addresses, shown) {
    return "sessions: left off what waits on Joel, out of his reach: "
        + addresses.map(address => Viewers.idSaid(address, shown)).join(" ");
}
function noLongerLeftOff(addresses, shown) {
    return "sessions: no longer left off what waits on Joel: "
        + addresses.map(address => Viewers.idSaid(address, shown)).join(" ");
}

// The want bell rung for a session, with the kind of want its presence
// names, or "a want" where it names none.
function wantBellRung(address, kind, shown) {
    const what = (kind ?? null) === null ? "a want" : Viewers.idSaid(kind, shown);
    return `sessions: rang the want bell for ${Viewers.idSaid(address, shown)} (${what})`;
}

// A viewer no kitty took, waited on no more, for the shell's own `why`.
function viewerGivenUp(id, why, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)}'s viewer waited on no more, as ${why}`;
}
