.pragma library

// Whom `qs ipc call launcher talkTo <said>` opens a talk to (Launcher.qml's
// talkTo), as a cell on the realm's map asks it (XUBK2E, 2026-11-15
// [2b5c927a]). What's said names one and nothing more: its first word
// alone, so a page asking it can never fill the field or send anything.
// The void is talked to on Super+S's line, its one place; a session by its
// address, in either case, gets its own Talk; anything else is nobody the
// launcher holds. That may still be a network, which serves no Talk and
// which only the agents daemon can tell, since the shell holds no list of
// them: the launcher asks it, so it can say why there's none (VKCF3Z,
// [e1eb0ebe]; Launcher.qml's networkAsked).
//
// `known` says what the launcher holds: `isVoid(said)` and
// `session(address)` for an address in capitals. Gives `{ to }`: "void",
// "session" with its `address`, or "none" with what was `said`.
const spaces = /\s+/u;

// The one name `said` gives: its first word, as talkTo and network read it.
function named(said) {
    const [name] = String(said ?? "").trim().split(spaces);
    return name;
}

// The address of the session `qs ipc call launcher goTo <said>` goes to,
// as a notice's Go To asks it (Launcher.qml's goToCell): whom `said`
// names, if a session, since only a session has a window; "" for the void,
// a network or nobody. `known` is as whom's.
function goesTo(said, known) {
    const found = whom(said, known);
    return found.to === "session" ? found.address : "";
}

// The session at `address`, in capitals, among `sessions`, each with its own `address`,
// its first, and its presence's `addresses`, every one it goes by: the one whose own it
// is, and only where it's nobody's own, the first that goes by it. The void names a cell
// by the address its owner's reply gave, which needn't be its first (8GYNJ6 [fe9ee10c]);
// taken in the order met, a session listing another's own address among its own would
// answer for it, to Go To, Talk To and Super+S's line alike (council 000006 over #8517).
// Null for none, and for no address, which a session not yet given one
// would otherwise answer to.
function sessionAt(sessions, address) {
    if (address === "") {
        return null;
    }
    const own = one => String(one.address ?? "").toUpperCase() === address;
    const goesBy = one => (one.presence?.addresses ?? [])
        .some(each => String(each).toUpperCase() === address);
    return sessions.find(own) ?? sessions.find(goesBy) ?? null;
}

function whom(said, known) {
    const name = named(said);
    if (name === "") {
        return { to: "none", said: name };
    }
    if (known.isVoid(name)) {
        return { to: "void" };
    }
    const address = name.toUpperCase();
    if (known.session(address)) {
        return { to: "session", address };
    }
    return { to: "none", said: name };
}
