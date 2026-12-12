// What the Marked Away piece says of its mark (MarkedAway.qml), worked
// out here, where a case reaches it (tests/piece-drawers.qml).
.pragma library
.import "../When.js" as When

// How far ahead of now a mark's time may read and still be one: a minute,
// for a file's time and the shell's clock read a moment apart. Past it the
// time is a wrong clock's, and "since tomorrow" is true of nothing.
const AHEAD = 60000;

// The words a line is said in. A stub until the fix beside its cases.
function words(said) {
    return said ?? {};
}

// What the piece says at its side and what its drawer's fact does, for a
// mark written at `since`, read at `now`, both in milliseconds. The side
// says the moment as the launcher says one (When.js's moment), so a mark a
// week old bears its date where a weekday alone read as last night's (a
// council, 2026-12-12); the fact says the whole day, which the row has no
// room for, with the year once it isn't this one. A time that is none, or
// one ahead of now, says only that the mark is on. `said` gives `on`,
// `since`, "since {when}", and what When.js's day takes.
function line(since, now, said) {
    if (!(since > 0) || since > now + AHEAD) {
        return { value: said.on, whole: "" };
    }
    const at = new Date(since);
    const day = at.getFullYear() === new Date(now).getFullYear() ? "dddd d MMMM"
        : "dddd d MMMM yyyy";
    return {
        value: String(said.since).replace("{when}", When.moment(since, now, said)),
        whole: `${said.date(at, day)}, ${When.clock(since)}`
    };
}
