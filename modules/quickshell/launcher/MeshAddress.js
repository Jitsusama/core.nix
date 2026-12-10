// A mesh address as the launcher's own files hold one, where a name is
// read from a record a session wrote rather than from the sessions the
// shell holds (PiSource.js holds those to the same shape): a look's
// address, the cell it names and its quest's last part, and a talk
// record's address. JavaScript's toUpperCase turns the long s into S, so
// a name put in capitals before it's held to the shape reads as another
// session's own, and Joel's answer to a look, or the talk shown as his
// with a session, went by it. Kept in one place beside the launcher's
// files, which the checks copy flat, and held to PiSource.js's rule by
// tests/pi-source.qml.
.pragma library

// ASCII letters and digits, twelve at most, as the agents daemon holds
// one (its address.rs).
const SHAPE = /^[A-Za-z0-9]{1,12}$/u;

// Whether `name` has an address's shape.
function shaped(name) {
    return typeof name === "string" && SHAPE.test(name);
}

// `name` in the capitals it's matched and steered by, or "" where it has
// no address's shape, which names no session.
function capitals(name) {
    return shaped(name) ? name.toUpperCase() : "";
}
