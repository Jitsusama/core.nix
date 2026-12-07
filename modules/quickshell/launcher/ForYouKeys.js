// Where the keys are and whether he has stayed, read for the sessions he
// cleared out of For You (ForYouGone.js's visited): he has been to one
// once the keys leave its own window for another having stayed there.
// Apart from the view, so tests/for-you.qml holds it in Qt's own engine.
.pragma library

// The address of the one session whose own window has the keys, `focused`
// its id as niri says it: none where no session's window is that one, or
// where several are placed in it, which nothing here can tell apart.
function windowsOwner(sessions, focused) {
    const there = (sessions ?? [])
        .filter(one => one?.window && String(one.window.id) === String(focused));
    return there.length === 1 ? String(there[0].address ?? "").toUpperCase() : "";
}

// How long the keys stay in a window before he counts as having been at
// it, in milliseconds: the pointer crossing a window gives it the keys
// here, and so does each column a walk passes, for less than this.
const STAYED = 3000;

// Where the keys are, before any window is known to have had them:
// which `window`, `since` when, and from when a layer has had them
// (`awayAt`), null while none does.
function keysNowhere() {
    return { window: null, since: 0, awayAt: null };
}

// Where the keys are once niri says `focused` has them at `now`, none
// while a layer does; the window they `left` having stayed in it, or
// null; and `at` when they left it. He was at a window until the keys
// left it for another, so it's as they leave that he has been, to all
// it asked while he was there. A layer taking them is no leaving, the
// launcher's own among those, and the time it has them is none in the
// window: the stay goes on as they come back, and where they go on to
// another window it ended as the layer took them.
function keysMoved(keys, focused, now) {
    if (focused === null) {
        const awayAt = keys.awayAt ?? now;
        return { keys: { window: keys.window, since: keys.since, awayAt }, left: null, at: now };
    }
    const until = keys.awayAt ?? now;
    if (keys.window !== null && String(keys.window) === String(focused)) {
        const since = keys.since + (now - until);
        return { keys: { window: keys.window, since, awayAt: null }, left: null, at: now };
    }
    const stayed = keys.window !== null && until - keys.since >= STAYED;
    const left = stayed ? keys.window : null;
    return { keys: { window: focused, since: now, awayAt: null }, left, at: until };
}

// Where the keys are once his d cleared an ask of the session whose
// window has them, at `now`: the stay in the window he pressed d from
// begins again, so that window counts only if he stays on after,
// whether the launcher shuts over it or takes him on.
function keysCleared(keys, now) {
    return { window: keys.window, since: now, awayAt: keys.awayAt === null ? null : now };
}
