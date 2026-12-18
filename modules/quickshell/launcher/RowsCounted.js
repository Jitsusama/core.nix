// The journal's lines naming the rows For You's head counts: nothing yet, so the cases
// in tests/rows-counted.qml fail on what they hold and not on a name that isn't there.
.pragma library

const NAMES_MOST = 0;
const NAME_MOST = 0;

function named(_item) {
    return "";
}

function stood(_figures) {
    return "[]";
}

function unheard(_sessions, _toDos, _looks) {
    return "";
}

function weighed(kept, _standing, _unheard, _now, _quiet, _bound) {
    return { kept, said: null, due: null };
}
