// The session a line of Super+S's is said over, where the agents daemon names
// none for its window. The daemon finds a session's window by the app id it
// was opened with, and the portal is one window he moves from cell to cell
// inside: the cell it shows now was never opened with that window's app id, so
// the daemon said nobody was in it, a line said over it went to the void with
// no session beside it, and a start typed there had no place to begin at
// (Joel's first, 2026-12-09 21:02Z, over his portal: "say which repository").
// The node does say which kitty pane each session is joined from, so the one
// joined from the kitty that draws the window is read from that instead. Never
// a guess: one session and one window it could be, or nobody.
// tests/talk-over.qml holds it to its cases in Qt's own engine.
.pragma library

// The app id a portal's window goes by (Sessions.qml's portalNamed).
const PORTAL = /^pi-session\.0(\d{5})+$/u;

// The session shown in `window`, niri's record of it (`{ id, pid, opened }`),
// or null: of `seen.sessions` (Sessions.qml's running), the only one the node
// says is joined from a pane of the kitty drawing that window (`seen.pidOf`
// gives a kitty's pid by its socket) that has no window of its own, or this
// one. That is taken only where it can be no other's: the window is a
// portal's, which shows one cell and is no session's own, or it's the one
// window its kitty draws among `seen.windows`. Two it could be is nobody.
function shownIn(window, seen) {
    const pid = String(window?.pid ?? "");
    if (pid === "") {
        return null;
    }
    const sessions = Array.isArray(seen?.sessions) ? seen.sessions : [];
    const joined = sessions.filter(one => one?.kitty
        && String(seen.pidOf(one.kitty.socket) ?? "") === pid
        && ((one.window ?? null) === null || one.window.id === window.id));
    if (joined.length !== 1) {
        return null;
    }
    const drawn = (Array.isArray(seen?.windows) ? seen.windows : [])
        .filter(other => String(other?.pid ?? "") === pid);
    const alone = drawn.length === 1 && drawn[0].id === window.id;
    return alone || PORTAL.test(String(window.opened ?? "")) ? joined[0] : null;
}

// Whom a line names of a session read that way, `{ to, name }` as the daemon's
// answer is read (launcher/Agents.qml's sessionIn), or null for none or one
// with no address to say it to.
function named(session) {
    const to = String(session?.address ?? "");
    return to === "" ? null : { to, name: String(session.title || to) };
}
