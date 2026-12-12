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
const OWN = {
    on: "on",
    since: "since {when}",
    yesterday: "yesterday",
    asking: "saying you're back",
    told: "said back, waiting for this machine's node to say so",
    refused: "still on: the press didn't take it off"
};

// What a press became, by what the door exited with (the harness's
// scripts/pi-here.ts): 0 marked him back, 1 marked nothing and said why,
// and 3 is a machine that keeps no mark, which is offered no press again.
// Anything else is a fault of ours: 2 is the door asked wrongly, 64
// say-back asked wrongly, and the rest a program that couldn't run.
const KINDS = { 0: "back", 1: "refused", 3: "never" };

// The word the row's note says for what a press became: a press that
// took nothing off says so whatever stopped it, and the drawer says why.
const NOTED = { back: "told", refused: "refused", never: "refused", fault: "refused" };

// The most of a door's line that is kept. The door's longest, a refusal
// naming a path, runs to some 330 characters.
const LINE_AT_MOST = 480;

// The name a program opens its line with: the door's, and say-back's.
const NAMED = /^(pi-here|say-back): /;

// One of the vocabulary's words, or the piece's own where it gives none
// or an empty one.
function own(said, name) {
    const given = said?.[name];
    return typeof given === "string" && given !== "" ? given : OWN[name];
}

// The words a line is said in: the vocabulary's (`said`, the mark's
// `said` in launcher/words/on.json), and the piece's own for each it
// leaves out or leaves empty, as a vocabulary a machine sets whole, written
// before these words, does. An empty word for yesterday is how When.js's
// day says today, so with none last night's mark read as tonight's, and a
// mark with no time had no side at all (a council, 2026-12-12).
function words(said) {
    return { on: own(said, "on"), since: own(said, "since"), yesterday: own(said, "yesterday") };
}

// What a press on the row became: its kind, read from the door's exit
// alone (`code`), and the door's line, the last it or say-back said
// (`said`, everything either wrote), without the program's name, held to
// one line of plain characters and cut, since it is said in the drawer
// and written in the journal. An exit that names a member every object
// has, as "constructor" does, is a fault like any other unknown.
function pressed(code, said) {
    const kind = KINDS[String(code)];
    const lines = String(said ?? "").split("\n").map(one => one.trim())
        .filter(one => one !== "");
    const last = lines.length > 0 ? lines[lines.length - 1] : "";
    const plain = Array.from(last.replace(NAMED, ""),
        each => each.charCodeAt(0) < 32 || each.charCodeAt(0) === 127 ? " " : each).join("");
    return {
        kind: typeof kind === "string" ? kind : "fault",
        line: plain.trim().slice(0, LINE_AT_MOST)
    };
}

// The row's note through a press (`press`, whether one is being asked
// and the kind of what the last became, or none): that it is being
// asked, then what it became, since that is what changed under his hand,
// and otherwise what the mark holds, or that it holds no knock where the
// machine sets no knock's sound (`knocks`).
function note(press, said, knocks) {
    const word = press?.asking === true ? "asking" : NOTED[press?.kind ?? ""];
    if (typeof word === "string") {
        return own(said, word);
    }
    return String((knocks ? said?.holds : said?.soundless) ?? "");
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
