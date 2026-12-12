.pragma library

// What each turn of a kept opening's waking does, and whether a refresh
// waits for one (Launcher.qml's wakeNext and refreshDue). A source woken
// says it changed, and its refresh was made in the turn its slice ran in:
// one such turn in his opening ran 22 ms (waking 5, placing the time 4,
// showing again 4, joining 3) and the stall it made held his keys 35 ms
// (2026-12-11). So a refresh due while the sources wake has a turn of its
// own, as one due while home was still to be found already had.

// Whether a refresh now due waits for a turn of the waking: while the
// opening's sources wake (`waking`) with a wait for the next turn live
// (`pending`), so a waking a throw left with no turn coming holds none.
// Never a key's or an act's own (`atOnce`), which is shown at once, nor
// the one a turn is making (`sliced`), and none once he has `typed`,
// when the rest wake in one turn and what's typed is searched at once.
function refreshWaits(stands) {
    return stands.waking && stands.pending
        && !(stands.typed || stands.atOnce || stands.sliced);
}

// What a turn does, from where the waking stands: whether the fill is
// still `finding` home, whether a refresh is `held`, how many sources
// are still `queued`, whether he has `typed`, and whether the turn
// before made a refresh and woke none (`refreshedLast`). The find is a
// turn alone. A held refresh is a turn alone too, but never two running
// while sources wait: the turn after wakes sources whatever is held, so a
// source that changes every frame keeps none asleep. Typed into, a held
// refresh shares its turn with the rest, which wake in one. With every
// source woken, a held refresh is the last turn and the waking ends with
// it, so a source that changes every frame holds no waking open either;
// with none held it ends in a turn that wakes none, a wait after its last
// slice, so what that slice's sources changed is held as any other's.
function does(stands) {
    if (stands.finding) {
        return { finds: true, refreshes: false, wakes: false, ends: false };
    }
    const last = stands.queued === 0;
    const refreshes = stands.held && (last || !stands.refreshedLast);
    const wakes = !last && (!refreshes || stands.typed);
    return { finds: false, refreshes, wakes, ends: last };
}
