.pragma library
.import "Sprouting.js" as Sprouting

// Starts Stopped, which Health's Starts says while Joel has stopped
// agents starting sessions (modules/agents/src/starts_stopped.rs): which
// act lifts the stop and who may, held here so
// modules/quickshell/tests/starts-stopped.qml reaches them in Qt's own
// engine. Starts steps in to it, so no Return on the row lifts a stop.

// Whether `one` is Let Them Start, the act that lifts the stop.
function lifts(one) {
    return one?.key === "verb:agents:starts:let" && typeof one.ask === "object"
        && one.ask !== null;
}

// Whether Let Them Start pressed now may ask: only Joel's own Return in
// the launcher, never a walk from outside (`launcher do`, `qs ipc call
// launcher run`), any program's an agent's among them, since both come
// on the shell's connection and the daemon takes the act from the shell
// alone. It fails closed, as a sprout does (Sprouting.fromJoel).
function mayLift(launcher) {
    return Sprouting.fromJoel(launcher);
}

// An ask as one of Agents' places sends it, or null where it lifts the
// stop and isn't Joel's own Return's. It is read of the ask itself as it
// is sent, so no lift rests on its act's key being the one `lifts` knows
// or on Agents having made its row: an act that reached the rows' own
// making would be sent whole for a walk (a council on the daemon's row,
// 2026-12-14).
function sent(ask, launcher) {
    return ask?.ask === "let-them-start" && !mayLift(launcher) ? null : ask;
}
