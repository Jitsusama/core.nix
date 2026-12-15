.pragma library

// What each turn of a kept opening's waking does, whether a refresh waits
// for one (Launcher.qml's wakeNext and refreshDue), whether its fill
// waits a turn behind what its turn already ran (turnHeld, fillWaits), and
// the mode that fill takes the keys in (takenIn). A source woken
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

// How long the turn of the loop running now has held the thread, in ms,
// from what KeyTimes says of the turns held from now on (`turns`, its
// heldTurns asked from this moment: only the running turn ends after
// it, and it's named only once it has held 2 ms): the last it names, and
// 0 where it names none, as where Qt's loop isn't glib's.
function turnHeld(turns) {
    const last = turns.length > 0 ? turns[turns.length - 1] : null;
    return last === null ? 0 : Math.max(0, last[1] - last[0]);
}

// The most turns a fill waits, so a daemon that speaks in every turn holds
// none off for good.
const FILL_TURNS_MOST = 3;

// Whether a kept opening's fill, brought by its frame, waits a turn of the
// loop before it runs (Launcher.qml's fillDue): where the turn it's asked
// in has already `held` the thread (turnHeld), by a daemon's line heard in
// it or by anything else, and it has `waited` fewer turns than the most.
// The loop let round first, the tick that says the thread is free and a
// key he typed are heard before the fill, not after both. It's asked
// again in the turn the wait ends in, which a line may have reached first.
// A key, a click and a share never ask: they fill at once themselves
// (Launcher.qml's filled), and a wait then finds nothing left to fill.
function fillWaits(held, waited) {
    return held > 0 && waited < FILL_TURNS_MOST;
}

// The mode an opening takes the keys in (Launcher.qml's open handler):
// "normal" where it's a kept card's fill (`byFill`) whose card landed in
// normal as it was drawn, stands there still and lands there again once
// filled (`lands`, what its landsOnFill held as the handler began), else
// "", the line's own. Taken on the find and landed in normal again, the
// fill turned the mode over twice more; each turn works the foot out anew,
// and the one to the find every row's keys, which are kept by mode. Joel's
// Super+N over a notice on screen filled with "keys", the lap round that
// first turn, at 2 to 3 ms that the same chord with none out never said
// (his journal, 2026-12-14), and a lab's 16 such fills each said that lap,
// 2 to 4 ms, where none of 16 says it once the line stays.
function takenIn(byFill, lands, mode) {
    const stays = byFill && lands !== null && lands.normal === true && mode === "normal";
    return stays ? "normal" : "";
}
