// Whether the launcher's foot names Return for a row (Launcher.qml's
// keysFor), here so tests/safe-word-rows.qml can hold it in Qt's own
// engine beside the rows that ask it.
.pragma library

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
