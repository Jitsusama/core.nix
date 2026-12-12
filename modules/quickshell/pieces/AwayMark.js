// What the Marked Away piece says of its mark (MarkedAway.qml), worked
// out here, where a case reaches it (tests/piece-drawers.qml).
.pragma library
.import "../When.js" as When

// How far ahead of now a mark's time may read and still be one: a minute,
// the grain of the piece's own clock, which reads now as its minute's
// start (MarkedAway.qml), so a mark written inside the minute reads up to
// a minute ahead of it. Past it the time is a wrong clock's, and "since
// tomorrow" is true of nothing.
const AHEAD = 60000;

// The piece's own words, said where the vocabulary gives none.
const OWN = { on: "on", since: "since {when}", yesterday: "yesterday" };

// The words a line is said in: the vocabulary's (`said`, the mark's
// `said` in launcher/words/on.json), and the piece's own for each it
// leaves out or leaves empty, as a vocabulary a machine sets whole, written
// before these words, does. An empty word for yesterday is how When.js's
// day says today, so with none last night's mark read as tonight's, and a
// mark with no time had no side at all (a council, 2026-12-12).
function words(said) {
    const given = said ?? {};
    const one = name => typeof given[name] === "string" && given[name] !== ""
        ? given[name] : OWN[name];
    return { on: one("on"), since: one("since"), yesterday: one("yesterday") };
}

// What a press on the row became, and what the row's note says through
// one: not yet written, their cases first (tests/piece-drawers.qml).
function pressed() {
    return { kind: "", line: "" };
}

function note(_press, said, knocks) {
    return String((knocks ? said.holds : said.soundless) ?? "");
}

// What the piece says at its side and what its drawer's fact does, for a
// mark written at `since`, read at `now`, both in milliseconds. The side
// says the moment as the launcher says one (When.js's moment), so a mark a
// week old bears its date where a weekday alone read as last night's (a
// council, 2026-12-12); the fact says the whole day, which the row has no
// room for, with the year once it isn't this one, as launcher/Moment.js's
// day says a full date: a copy of its rule, since that file is the
// launcher's and this one is read by a case that copies no launcher file.
// A time inside the minute's allowance is said as now, so one a moment
// ahead across midnight isn't read as tomorrow's weekday. A time that is
// none, one further ahead, or any read against a now that is no number,
// says only that the mark is on. `said` gives `on`, `since`, "since
// {when}", and what When.js's day takes (`words` above, with a `date`).
function line(since, now, said) {
    if (!(since > 0 && since <= now + AHEAD)) {
        return { value: said.on, whole: "" };
    }
    const stood = Math.min(since, now);
    const at = new Date(stood);
    const day = at.getFullYear() === new Date(now).getFullYear() ? "dddd d MMMM"
        : "dddd d MMMM yyyy";
    return {
        // Filled by a function, so a word with a pattern's marks in it,
        // "$&", is said as it is.
        value: String(said.since).replace("{when}", () => When.moment(stood, now, said)),
        whole: `${said.date(at, day)}, ${When.clock(stood)}`
    };
}
