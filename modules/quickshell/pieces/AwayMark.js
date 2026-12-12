// What the Marked Away piece says of its mark (MarkedAway.qml), worked
// out here, where a case reaches it (tests/piece-drawers.qml).
.pragma library
.import "../When.js" as When

// It says nothing yet: the cases are written against this.
function line(_since, _now, _said) {
    return { value: "", whole: When.clock(0).slice(0, 0) };
}
