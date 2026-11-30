// The launcher's foot keys for the row landed on (Launcher.qml's keysFor),
// here so tests/safe-word-rows.qml can hold in Qt's own engine which way
// the foot goes, and that a row saying its Return does nothing loses it
// only where the foot names the row's own keys.
.pragma library

// The foot's keys for `choice`, as Launcher.qml's keysFor asks them: a
// paged drawer's own keys (`paged`, its mode, or ""), none for a row whose
// thing has gone, visual's keys for the selection, else the row's keys
// with Return dropped where the row says it does nothing (keysOf). The
// launcher gives the keys of each way (`ways`), which read its state, so
// only the order of the ways and where Return is dropped are held here.
function keysFor(choice, paged, visual, ways) {
    if (paged !== "") {
        return ways.drawerKeys(paged);
    }
    if (!choice || choice.gone) {
        return [];
    }
    // Visual's Return opens the selection's rows, not the cursor row, so
    // it is named whatever the cursor row says of its own Return.
    if (visual) {
        return ways.visualKeys(choice);
    }
    return keysOf(choice, ways.rowKeys(choice));
}

// A row's foot keys, Return's left out where the row says Return on it
// does nothing (`returnsNothing`), as a safe-word stop with no web link
// says (pineapple's SafeWord.qml): its run opens nothing there, so
// "↵ open" named a key that did nothing. Only a row saying so loses it,
// its other keys kept, so every other kind's foot is as keysFor made it,
// a `still` row's included.
function keysOf(row, keys) {
    if (row?.returnsNothing !== true) {
        return keys;
    }
    return keys.filter(key => key[0] !== "\u21b5");
}
