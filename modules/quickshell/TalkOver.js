// The session a line of Super+S's is said over, where the agents daemon names
// none for its window. The daemon keeps a window only for a session of this
// machine's, found by the app id it was opened with. So it names none for a
// cell on another machine, though its own window stands here, opened by Go
// To; and none for the portal, one window he moves from cell to cell inside,
// since the cell it shows now was never opened with that window's app id. A
// line said over either went to the void with no session beside it, and a
// start typed there had no place to begin at (Joel's first, 2026-12-09
// 21:02Z, over his portal: "say which repository"). The shell finds each
// session's own window where the node says one, and the node says which
// kitty pane a session is joined from, so the session is read from those
// instead. Never a guess: one session and one window it could be, or nobody.
// tests/talk-over.qml holds it to its cases in Qt's own engine.
.pragma library

// The shape of a mesh address, as TalkStarts.js holds one the void is told.
const ADDRESS = /^[A-Z0-9]{1,12}$/u;

// The sessions of `sessions` joined from a pane of the kitty whose pid is
// `pid` that have no window of their own, `pidOf` giving a kitty's pid by
// its socket.
function paned(sessions, pid, pidOf) {
    return sessions.filter(one => one?.kitty && (one.window ?? null) === null
        && String(pidOf(one.kitty.socket) ?? "") === pid);
}

// The session shown in `window`, niri's record of it (`{ id, pid, opened }`),
// or null, of `seen.sessions` (Sessions.qml's running). First the one whose
// own window it is, as the shell found it by the app id it was opened with:
// that is no guess, and held to the rule below, a cell's own window among the
// many its kitty draws was nobody's, as every join of a cell on another
// machine is drawn (a council, 2026-12-09). Else the only one the node says is
// joined from a pane of the kitty drawing that window (`seen.pidOf` gives a
// kitty's pid by its socket) that has no window of its own, taken only where
// it can be no other's: the window is a portal's (`seen.isPortal` of its app
// id, Sessions.qml's aPortalsName), which shows one cell and is no session's
// own, or it's the one window its kitty draws among `seen.windows`. Two it
// could be is nobody. Today the node says a window only for a session held
// on this machine, so a cell on another is its own window's once the node
// says the window it's joined in.
function shownIn(window, seen) {
    if ((window ?? null) === null) {
        return null;
    }
    const sessions = Array.isArray(seen?.sessions) ? seen.sessions : [];
    const own = sessions.filter(one => (one?.window ?? null) !== null
        && one.window.id === window.id);
    if (own.length > 0) {
        return own.length === 1 ? own[0] : null;
    }
    const pid = String(window.pid ?? "");
    if (pid === "") {
        return null;
    }
    const joined = paned(sessions, pid, seen?.pidOf);
    if (joined.length !== 1) {
        return null;
    }
    const drawn = (Array.isArray(seen?.windows) ? seen.windows : [])
        .filter(other => String(other?.pid ?? "") === pid);
    const alone = drawn.length === 1 && drawn[0].id === window.id;
    return alone || seen.isPortal(String(window.opened ?? "")) === true ? joined[0] : null;
}

// Whom a line names of a session read that way, `{ to, name }` as the daemon's
// answer is read (launcher/Agents.qml's sessionIn), its address in capitals
// as the daemon gives one, or null for none or one whose address isn't the
// shape of one: a session elsewhere writes its own, and the void is told it
// on a line of its own.
function named(session) {
    const to = String(session?.address ?? "").toUpperCase();
    return ADDRESS.test(to) ? { to, name: String(session.title || to) } : null;
}
