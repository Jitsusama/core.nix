// Every receptor of the realms this machine's nodes run, as Receptors
// shows them: each row's name, note and side, its drawer, the order they
// come in and how many stand each way, from the records the realms'
// mycelium nodes serve (kind `receptor`, mycelium's PROTOCOL.md). A
// receptor takes in one outside source, Slack or mail or a host's
// changes, and says how it stands in counts and times alone, never what
// it read, so nothing here can show a message. Joel asked where the
// receptors stood and had to ask a session (4 December 2026: "where are
// we on this?"); this is the answer drawn where he works. Said in one
// place, out of Receptors.qml, so tests/receptors.qml holds it in Qt's own
// engine. Nothing here judges a receptor: reading, quiet, failing and off
// are the node's words, which weighs each every thirty seconds, and a
// figure a node didn't say is left out rather than made up.
.pragma library

const BETWEEN = " \u00b7 ";
const MINUTE = 60;
// The ways one stands, the ones that want a look first.
const STATES = ["failing", "off", "reading", "quiet"];

// The words Receptors says, filled in: `said` is the vocabulary's own,
// words.json's receptors.said.
function filled(said, key, fills) {
    let text = String(said[key] ?? key);
    for (const name of Object.keys(fills ?? {})) {
        text = text.split(`{${name}}`).join(String(fills[name]));
    }
    return text;
}

// How it stands, as the node says it: one of STATES, or "" for a word
// this doesn't know, which is said as it came rather than as another.
function stateOf(record) {
    const state = String(record?.state ?? "");
    return STATES.includes(state) ? state : "";
}

// Whether it's reading its source at all: failing or off, it isn't.
function stands(record) {
    const state = stateOf(record);
    return state === "reading" || state === "quiet";
}

// A source's name: the vocabulary's where it names the part ("GitHub"),
// asked of `name`, which says a part it doesn't know as its id, else the
// source's own word with a capital, so one a table of senses names still
// reads as a name.
function named(record, name) {
    const source = String(record?.source ?? "");
    const part = `source:${source}`;
    const known = String(name(part) ?? "");
    return known === "" || known.endsWith(part)
        ? source.charAt(0).toUpperCase() + source.slice(1) : known;
}

// A count the node said, or null where it said none: a whole number, not
// below nothing.
function count(value) {
    return Number.isInteger(value) && value >= 0 ? value : null;
}

// The key of a receptor's row: its realm, source and machine, since two
// realms may each read the same source.
function rowKey(record) {
    return `receptors:${record.realm ?? ""}/${record.source ?? ""}@${record.machine ?? ""}`;
}

// Whether a record is a receptor's at all: it names its source.
function sourced(record) {
    return String(record?.source ?? "") !== "";
}

// The receptors in the order they're listed: those failing, then those
// off, then those reading, then those quiet, each by name and then by
// realm, named as `name` names a part. One whose state this doesn't know
// comes last.
function ordered(records, name) {
    const rank = record => {
        const at = STATES.indexOf(stateOf(record));
        return at < 0 ? STATES.length : at;
    };
    const ranked = records.filter(sourced).map(record => ({ record, rank: rank(record),
        name: named(record, name).toLowerCase(), realm: String(record.realm ?? "") }));
    ranked.sort((one, other) => one.rank - other.rank
        || (one.name < other.name ? -1 : Number(one.name > other.name))
        || (one.realm < other.realm ? -1 : Number(one.realm > other.realm)));
    return ranked.map(one => one.record);
}

// A moment as the launcher says one: its time, "15:32", with its day
// before it where that isn't today, "yesterday 23:40"; nothing where the
// node says none.
function when(at, place) {
    const time = Date.parse(String(at ?? ""));
    if (Number.isNaN(time)) {
        return "";
    }
    return [place.day(time, place.now), place.clock(time)].filter(part => part !== "")
        .join(" ");
}

// A row's note, what it took in: this hour, today, and how much of today's
// was addressed to Joel, which is left out where none was. A count the
// node didn't say is left out, and with none said, so is the note. Its
// realm leads only where two realms are listed.
function note(record, place) {
    const { said } = place;
    const counts = record.counts ?? {};
    const hour = count(counts.hour);
    const today = count(counts.today);
    const addressed = count(counts.addressed);
    return [
        place.realms > 1 ? String(record.realm ?? "") : "",
        hour === null ? "" : filled(said, "hour", { count: hour }),
        today === null ? "" : filled(said, "today", { count: today }),
        addressed === null || addressed === 0 ? ""
            : filled(said, "addressed", { count: addressed })
    ].filter(part => part !== "").join(BETWEEN);
}

// A row's side, how it stands: the node's word for it, then when it last
// read its source, said as the last time where it's failing or off.
function side(record, place) {
    const { said } = place;
    const state = stateOf(record);
    const read = when(record.read_at, place);
    const word = state === "" ? String(record.state ?? "") : filled(said, state);
    const timed = read === "" ? "" : filled(said, stands(record) ? "asOf" : "lastRead",
        { time: read });
    return [word, timed].filter(part => part !== "").join(BETWEEN);
}

// How often it reads its source: "every 60 s", or in minutes where they're
// whole, "every 5 min".
function every(seconds, said) {
    const each = count(seconds);
    if (each === null || each === 0) {
        return "";
    }
    return each % MINUTE === 0 ? filled(said, "minutes", { count: each / MINUTE })
        : filled(said, "seconds", { count: each });
}

// A fact of the drawer, or none where its value isn't said.
function fact(label, value) {
    return value === "" || value === null || value === undefined ? null
        : { label, value: String(value) };
}

// A receptor's drawer, from how it stands to what keeps it: its state,
// when it last read and how often it does, what it took in, how many
// units are wanted of it, since when its keeper has said so, then its
// machine and its keeper's process. Never the row's note again as words:
// each count is a figure of its own. The eyebrow says where and what kind
// of thing it is, "on work \u00b7 receptor".
function drawer(record, place) {
    const { said } = place;
    const part = place.named;
    const counts = record.counts ?? {};
    const state = stateOf(record);
    const facts = [
        fact(part("state"), state === "" ? String(record.state ?? "") : filled(said, state)),
        fact(part("read"), when(record.read_at, place)),
        fact(part("every"), every(record.every, said)),
        fact(part("hour"), count(counts.hour)),
        fact(part("today"), count(counts.today)),
        fact(part("addressed"), count(counts.addressed)),
        fact(part("wanted"), count(record.wanted)),
        fact(part("since"), when(record.since, place)),
        fact(part("machine"), record.machine ?? ""),
        fact(part("process"), count(record.pid))
    ];
    return {
        eyebrow: filled(said, "on", { realm: record.realm ?? "" }),
        title: named(record, part),
        facts: facts.filter(one => one !== null)
    };
}

// How many stand each way, those that want a look first: "1 failing, 5
// reading, 1 quiet"; "" with none listed.
function counted(records, said) {
    return STATES.map(state => {
        const many = records.filter(record => sourced(record) && stateOf(record) === state)
            .length;
        return many === 0 ? "" : filled(said, `count:${state}`, { count: many });
    }).filter(part => part !== "").join(", ");
}
