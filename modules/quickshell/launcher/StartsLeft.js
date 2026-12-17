// The cells Joel started from Start New Work and left before they stood,
// which For You holds until he's been to each (Agents.qml's openOne and
// forYou): where no card is drawn, as on his laptop, the notice saying one
// was up was only counted and then kept in History, which offers no Go To,
// so a cell he'd walked away from opened from Agents alone (a VM set as
// his machine, 2026-12-16). Each is `{ address, title, machine, at }`: its
// session's address as its session says it, what it's for, where it runs
// and when it was up.
// Kept apart from the QML so Qt's own engine holds it (tests/start-new-work.qml).
.pragma library

// An address as two are compared, since a session answers to its own in
// either case (Sessions.qml's visit).
function capitals(address) {
    return String(address ?? "").toUpperCase();
}

// Whether `one` is a start as it's kept, as a file read back may not be.
function whole(one) {
    return one !== null && typeof one === "object" && typeof one.address === "string"
        && one.address !== "" && typeof one.title === "string"
        && typeof one.machine === "string" && Number.isFinite(one.at);
}

// `kept` with `one` left too, the last of them, in place of an earlier one
// at its address; the same list for one that names no cell.
function left(kept, one) {
    const made = { address: String(one?.address ?? ""), title: String(one?.title ?? ""),
        machine: String(one?.machine ?? ""), at: Number(one?.at) };
    return whole(made) ? without(kept, made.address).concat([made]) : kept;
}

// `kept` without the one at `address`, as he's been to its cell. The same
// list where it holds none there, so what's bound to it isn't made again
// at every cell he goes to.
function without(kept, address) {
    const gone = capitals(address);
    return kept.some(one => capitals(one.address) === gone)
        ? kept.filter(one => capitals(one.address) !== gone) : kept;
}

// Those of `kept` whose cell is still among `addresses`, the sessions
// running and parked: one ended has nothing to go to. The same list while
// each still is, for the reason `without` gives.
function standing(kept, addresses) {
    const here = addresses.map(capitals);
    const stands = one => here.includes(capitals(one.address));
    return kept.every(stands) ? kept : kept.filter(stands);
}

// What the file `text` holds of them, none where it says no list, and
// never one out of shape, as a file written by another shell may hold.
function read(text) {
    let said = null;
    try {
        said = JSON.parse(text);
    } catch (_unread) {
        said = null;
    }
    return Array.isArray(said) ? said.filter(whole) : [];
}
