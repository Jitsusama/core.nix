// The journal's lines naming the rows For You's head counts. Its head says figures, "3
// need you \u00b7 2 important \u00b7 14 of interest", one for each menu that holds something
// (once "14 to do \u00b7 1 to look at \u00b7 7 to try"), and until this nothing the shell
// wrote said which rows made them: when the figures rose by seven at one update while the
// to-do daemon's counts stood still (2026-12-18), nobody reading the journal could name the
// rows, or tell a thing hidden before from one counted twice. So the shell says them: once
// as it starts, every figure with each row it counts, and after that one line at each
// change of the counted rows, with what each figure gained and let go.
//
// The names are the rows a figure counts and nothing else: a row the bands hold that no
// figure counts, as an ask he has answered, is handed here in none (Now.qml's headRows).
// So a figure whose count is another number than its rows is a fault in how the two are
// made, and the line says both rather than hide it. Whoever changes what the head counts
// changes the rows handed here with it; the lines follow whatever figures they are given.
//
// No name holds a word of its row. A row's title, body and line may hold what he typed
// or a fact of his, and the journal is read off the machine, so a name is what the row
// is (an ask, a to-do, a look, a landing, a notice), then the id, address or key it is
// kept by, and any part that holds anything but an id's letters is said as `unnamed`.
//
// Both lines open alike and keep their parts in one order, so one search finds them and
// a reader splits them without knowing the figures: the opening, every figure's count,
// a phrase that tells the first line from a change, a colon, then a part a figure split
// by `; `, its names split by spaces, `=` before a row held, `+` one gained and `-` one
// let go.
//
// Known wrong: a line past its cap names only so many rows, so what it leaves counted is
// named by no line. An ask is named with no time, so one raised again is the same row
// and its raising is no line. A to-do with no id says only its hypha. And a row that
// goes and is back within one pass of the shell writes nothing.
//
// Apart from the view, and importing nothing, so tests/rows-counted.qml holds it in Qt's
// own engine.
.pragma library

// The most rows a line names, and the most letters a name holds.
const NAMES_MOST = 64;
const NAME_MOST = 96;

// The lines' fixed words, in plain letters alone.
const OPENING = "Now: For You's head counts ";
const FIRST = ", its rows as this shell first heard its sources: ";
const MOVED = ", moved by these rows: ";

const UNNAMED = "unnamed";

// The letters an id, an address or a key is written in. Anything else, a space above
// all, is somebody's words.
const LAWFUL = /^[A-Za-z0-9_:.@#/+-]+$/u;

// What a name's stamp of what its thing says looks like (ForYouAsks.js's named).
const STAMPED = / ~[0-9a-f]{12}$/u;

// How many parts a landing's key holds: who landed it, its ref and when.
const LANDING_PARTS = 3;

// What each name For You's items go by opens with (Now.qml's forYouItems), a session's
// ask by ForYouAsks.js's wantNamed, one standing by NotPresenting.js's named, the
// sessions to reopen by ForYouGone.js's reopenItem, a landing by the key Agents.qml
// gives its row, and an answer that reached nobody by the agents daemon's key for it.
const WANT = "want:";
const TO_DO = "item:";
const LOOK = "look:";
const NOTICE = "notice:";
const CRITICAL = "critical-notice:";
const STANDS = "stands:";
const GIVEN = "given:";
const LANDING = "given:on:waiting:try:";
const REOPEN = "agents:to-reopen";
const UNGIVEN = "answer-ungiven:";

// A part of a name: itself where it is written in an id's letters, and `unnamed` where
// it holds anything else or nothing.
function part(text) {
    const said = String(text ?? "");
    return LAWFUL.test(said) ? said : UNNAMED;
}

// Which feed gave a session's ask: one the daemon keeps while its session is unheard,
// one beside its session's first, or that first (Now.qml's forYouItems marks the first
// two). It sorts a thing hidden before from one counted twice: two of one name in a
// figure are one ask twice, and two feeds' are two asks.
function feedOf(item) {
    if (item.unheard !== undefined) {
        return "ask-kept";
    }
    return item.wants === undefined ? "ask" : "ask-beside";
}

// A session's ask: its feed, its address and its kind, and never since when, which is
// new at each turn its session takes (ForYouAsks.js).
function askNamed(rest, item) {
    const [address, kind] = rest.split(":");
    return `${feedOf(item)}:${part(address.toUpperCase())}:${part(kind)}`;
}

// A landing by its key, who landed it, its ref and when, a space apart (the agents
// daemon's landed.rs), said with an underscore for each space; one of another shape
// holds somebody's words.
function landingNamed(key) {
    const parts = key.split(" ");
    return parts.length === LANDING_PARTS && parts.every(each => LAWFUL.test(each))
        ? `landing:${parts.join("_")}` : `landing:${UNNAMED}`;
}

// What an item is said as, by what its name opens with, the first that fits, each
// handed the rest of the name and the item. A to-do is read from its record and never
// from its name, which holds its title where it has no id (Waiting.js's identity).
const SAID_AS = [
    [REOPEN, () => "reopen"],
    [WANT, askNamed],
    [TO_DO, (_rest, item) => `to-do:${part(item.toDo?.quest)}:${part(item.toDo?.id)}`],
    [LOOK, rest => `look:${part(rest)}`],
    [CRITICAL, rest => `critical-notice:${part(rest)}`],
    [NOTICE, rest => `notice:${part(rest)}`],
    [STANDS, rest => `stands:${part(rest.split(":")[0])}`],
    [LANDING, landingNamed],
    [GIVEN, rest => `given:${part(rest)}`],
    [UNGIVEN, rest => `answer-ungiven:${part(rest)}`]
];

// An item of a shape none of those is: its kind alone, where that is a word of the
// launcher's.
function unknownNamed(item) {
    const kind = String(item?.kind ?? "");
    return LAWFUL.test(kind) ? `${UNNAMED}:${kind}` : UNNAMED;
}

// The name the journal says one of For You's items by: what it is, then where it came
// from, cut at the cap.
function named(item) {
    const is = String(item?.is ?? "").replace(STAMPED, "");
    const fits = SAID_AS.find(([lead]) => is.startsWith(lead));
    const name = fits ? fits[1](is.slice(fits[0].length), item) : unknownNamed(item);
    return name.slice(0, NAME_MOST);
}

// Names in one order, the second of one name numbered, and the third: two of a name are
// one thing counted twice, and said apart a gain and a letting go of it can't cancel by
// eye.
function numbered(names) {
    const seen = {};
    return names.slice().sort().map(name => {
        seen[name] = (seen[name] ?? 0) + 1;
        return seen[name] > 1 ? `${name}:${seen[name]}` : name;
    });
}

// What stands, as words: each figure, `{ says, count, rows }`, by the words the journal
// says it in, what the head counts and its rows by name. Words, so it reads the same
// while the counted rows are the same ones however they came, and what hears it is told
// only as one moves.
function stood(figures) {
    return JSON.stringify((figures ?? []).map(figure => ({ says: String(figure.says),
        count: Number(figure.count ?? 0), names: numbered((figure.rows ?? []).map(named)) })));
}

// The sources not yet heard, by the launcher's word for each, as a line says them, or ""
// where all were: whether the node's sessions, the to-do daemon and the looks were each
// heard.
function unheard(sessions, toDos, looks) {
    const none = [[sessions, "the sessions"], [toDos, "the to-dos"], [looks, "the looks"]]
        .filter(([heard]) => heard !== true).map(([, word]) => word);
    const last = none.pop() ?? "";
    return none.length > 0 ? `${none.join(", ")} and ${last}` : last;
}

// Every figure's count, zero too, with how many rows it named where that is another
// number.
function headSaid(figures) {
    return figures.map(figure => `${figure.count} ${figure.says}`
        + (figure.count === figure.names.length ? "" : ` (${figure.names.length} rows)`))
        .join(", ");
}

// A line's parts, each a figure's `[lead, marked]`: its lead, then as many of its marked
// names as the line may still name, and how many more where it is cut.
function partsSaid(parts) {
    let left = NAMES_MOST;
    return parts.map(([lead, marked]) => {
        const shown = marked.slice(0, left);
        left -= shown.length;
        const more = marked.length - shown.length;
        return [lead].concat(shown, more > 0 ? [`and ${more} more`] : []).join(" ");
    }).join("; ");
}

// The first line: every figure with its count, then each figure that counts a row with
// its rows; `unheardSaid` names the sources not heard by then.
function wholeSaid(now, unheardSaid) {
    const parts = now.filter(figure => figure.names.length > 0)
        .map(figure => [figure.says, figure.names.map(name => `=${name}`)]);
    const cause = unheardSaid === "" ? FIRST : `, its rows with ${unheardSaid} not yet heard: `;
    return `${OPENING}${headSaid(now)}${cause}${parts.length > 0 ? partsSaid(parts) : "none"}`;
}

// A change's line: every figure with its count, then each figure that moved, with what
// it counted and counts, the rows it gained and those it let go.
function movedSaid(before, now) {
    const parts = [];
    for (const figure of now) {
        const was = before.find(each => each.says === figure.says) ?? { count: 0, names: [] };
        const gained = figure.names.filter(name => !was.names.includes(name));
        const letGo = was.names.filter(name => !figure.names.includes(name));
        if (gained.length > 0 || letGo.length > 0 || was.count !== figure.count) {
            parts.push([`${figure.says} ${was.count}>${figure.count}`,
                gained.map(name => `+${name}`).concat(letGo.map(name => `-${name}`))]);
        }
    }
    return `${OPENING}${headSaid(now)}${MOVED}${partsSaid(parts)}`;
}

// Since when every source has been heard and the rows have stood as they stand, or null
// while a source is unheard.
function calmSince(kept, standing, unheardSaid, now) {
    if (unheardSaid !== "") {
        return null;
    }
    return kept?.standing === standing && typeof kept.calm === "number" ? kept.calm : now;
}

// What the journal is told as the head is weighed: `standing` is what stands (stood),
// `unheardSaid` the sources not yet heard (unheard) and `kept` what the last weighing
// kept, {} as a shell starts. `said` is the line, or null: the first once every source
// was heard and the rows have stood still since for `quiet`, so a source's catch-up as
// the shell starts writes no line of its own, or once `bound` has passed whatever was
// heard; from then a line whenever what stands reads otherwise than the last line left
// it, and none while it reads the same, the same `kept` given back. `due` is in how
// many milliseconds to weigh again, or null once the first line is said, so one timer
// is set and nothing wakes for a head that stands. `clock` hands in the time, `now`,
// with `quiet` and `bound`, each in milliseconds.
function weighed(kept, standing, unheardSaid, clock) {
    const { now, quiet, bound } = clock;
    if (typeof kept?.told === "string") {
        return kept.told === standing ? { kept, said: null, due: null }
            : { kept: { told: standing }, due: null,
                said: movedSaid(JSON.parse(kept.told), JSON.parse(standing)) };
    }
    const began = kept?.began ?? now;
    const calm = calmSince(kept, standing, unheardSaid, now);
    if ((calm !== null && now - calm >= quiet) || now - began >= bound) {
        return { kept: { told: standing }, due: null,
            said: wholeSaid(JSON.parse(standing), unheardSaid) };
    }
    return { kept: { began, standing, calm }, said: null,
        due: Math.min(began + bound - now, calm === null ? bound : calm + quiet - now) };
}
