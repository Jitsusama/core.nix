// The session work's journal lines whose outside words no rule upstream
// holds to a plain word's letters, each built whole here, so the places
// cases hold the very line Sessions.qml says rather than only the builders
// it calls. A word from a presence, a hand-over, a give-up or a file is
// said through Viewers.js, so no line end or hidden mark in it can forge a
// line of its own, and no id on these lines is bare past what's shown. The
// lines saying an id held upstream (Reopening.plainId, aViewersName and
// the walk's wordable) still say it bare, uncut.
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
// or back on as they come into it, by address: the first ADDRESSES_SAID
// and how many more, since a realm's presences set how many there are and
// a line past what the journal takes whole is split where their words are.
const ADDRESSES_SAID = 20;
function addressesSaid(addresses, shown) {
    const more = addresses.length - ADDRESSES_SAID;
    return addresses.slice(0, ADDRESSES_SAID).map(address => Viewers.idSaid(address, shown))
        .join(" ") + (more > 0 ? ` and ${more} more` : "");
}
function leftOff(addresses, shown) {
    return "sessions: left off what waits on Joel, out of his reach: "
        + addressesSaid(addresses, shown);
}
function noLongerLeftOff(addresses, shown) {
    return `sessions: no longer left off what waits on Joel: ${addressesSaid(addresses, shown)}`;
}

// The asks a reopened session's landing was still behind as its wait
// ended, in the order niri carries them out: a window by its id, or a
// screen's empty workspace, come home with no window (a null ask).
function behindSaid(asks) {
    return asks.map(ask => (ask === null ? "an empty workspace" : `window ${Number(ask)}`))
        .join(" and ");
}

// A reopened session's landing never told focused as its wait ended, with
// the asks it was still behind, as niri telling it later is taken for
// Joel's move.
function placeUntold(id, asks, shown) {
    const behind = asks.length > 0 ? `, behind ${behindSaid(asks)}` : "";
    return `sessions: ${Viewers.idSaid(id, shown)}'s place not told focused as its wait `
        + `ended${behind}`;
}

// The want bell rung for a session, with the kind of want its presence
// names, or "a want" where it names none.
function wantBellRung(address, kind, shown) {
    const what = (kind ?? null) === null ? "a want" : Viewers.idSaid(kind, shown);
    return `sessions: rang the want bell for ${Viewers.idSaid(address, shown)} (${what})`;
}

// A viewer no kitty took, waited on no more, for the shell's own `why`,
// one of its fixed sayings, never an outside word, which is said bare.
function viewerGivenUp(id, why, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)}'s viewer waited on no more, as ${why}`;
}
