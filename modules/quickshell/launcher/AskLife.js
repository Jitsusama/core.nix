// The shell's check of its own list: every ask of Joel's the agents daemon serves is held
// against the rows For You gives a place, and one that stands as none past a bound is said
// once in the journal, as the shell's own pain. Until this, the shell said why it left a row
// off where it meant to (SessionLines.js's leftOff) and nothing at all where it didn't, so
// only a watcher reading the daemon's list beside his found an ask gone from it (three times
// on 2026-12-17, each for minutes). The line is plain words with a fixed opening: the
// journal's follower counts it by a row of its table (modules/pi/journal-pain/lines.nix)
// under the name `ask-life`, and five alike in a day reach a cell with nobody watching.
//
// It reads no reason. An ask he put off, or took out of For You, is his own doing and is
// never asked of (Sessions.qml's asksStanding leaves those out, and the rows are read
// before what he took out is taken off). Anything else the daemon serves and his list
// lacks is said, whatever part of the shell left it off and whether it meant to. So one
// the daemon's record still serves after its session's presence let it go is said here
// too, though the lag is the daemon's: the line says what his list lacked, not whose
// fault it was.
//
// Known wrong: only a question and an approval are held. A want of another kind has its row
// by another road, or none on purpose (an action is a to-do's, a secret asked for is put to
// him elsewhere), and a look that only shows him something waits on nobody. An item whose
// row can't be made as he steps in still reads as a row here. An ask is told from
// another by its session, its kind and since when, so two a session said in one instant
// read as one. An approval of a session with a look standing among his looks reads as
// that look whatever instant either bears, so a second approval of that session's on no
// row is missed. And an ask of a session the shell holds no more, which the daemon doesn't
// say it keeps unheard, is left to the daemon to say.
//
// Apart from the view, and importing nothing, so tests/ask-life.qml holds it in Qt's own
// engine.
.pragma library

// The kinds of want that are asks of his with a row of their own.
const ASKED = ["question", "approval"];

// The one answer a look asking nothing back offers (Shows.js's SEEN).
const SEEN = "seen";

const BETWEEN = "\u241f";

// The line's fixed words, whole on one line of this file and in plain letters alone: the
// follower's table is held to them (pi-reads-words-their-programs-still-write), so a
// reword here fails there first. It opens as Now's lines do, which says it.
const LEFT = "Now: an ask the agents daemon serves stood on no row of his list, of ";

// What an ask is told apart by: its session's address in capitals, its kind and the
// instant it has stood since, or "" where that is no time. The instant, not its text:
// a look's id says it to the millisecond and a record as its session wrote it.
function keyOf(address, kind, since) {
    const at = typeof since === "number" ? since : Date.parse(String(since ?? ""));
    return Number.isFinite(at)
        ? [String(address ?? "").toUpperCase(), String(kind ?? ""), at].join(BETWEEN) : "";
}

// Whether a thing the daemon serves only shows him something, as the daemon judges what
// it serves (modules/agents/src/wants.rs's shown_alone).
function shownAlone(thing) {
    const choices = thing?.answers?.choices;
    return thing?.wants === "approval" && Array.isArray(choices) && choices.length === 1
        && choices[0]?.value === SEEN && thing.answers.own !== true && thing.rings !== true;
}

// Whether a thing a session asks is one For You gives a row at all: what it leads with,
// or one beside that which the daemon names (ForYouAsks.js's beside makes no row of one
// it doesn't). Of a session the shell holds none of (`held` false), only what the daemon
// says it keeps while that session is unheard, which has a row made of its record
// (Now.qml's unheardRow): any other is a session ended or begun again, the daemon's to say.
function rowed(thing, held) {
    if (thing?.beside === true) {
        return held && String(thing.known ?? "") !== "";
    }
    return held || thing?.unheard === true;
}

// The asks the daemon serves that are his to answer, from what each session asks that he
// hasn't put off (`standing`, Sessions.qml's asksStanding, by address), each by its key;
// `live` are the addresses of the sessions the shell holds, running or parked.
function served(standing, live) {
    const keys = [];
    const here = (live ?? []).map(address => String(address).toUpperCase());
    for (const address of Object.keys(standing ?? {})) {
        const held = here.includes(address.toUpperCase());
        for (const thing of standing[address] ?? []) {
            const key = ASKED.includes(thing?.wants) && !shownAlone(thing) && rowed(thing, held)
                ? keyOf(address, thing.wants, thing.since) : "";
            if (key !== "" && !keys.includes(key)) {
                keys.push(key);
            }
        }
    }
    return keys.sort();
}

// The ask a row's name says (ForYouAsks.js's wantNamed: `want:`, its address, its kind and
// since when, which holds colons of its own), or "" where it names none.
function ofName(name) {
    const parts = String(name ?? "").split(":");
    return parts.length > 3 && parts[0] === "want"
        ? keyOf(parts[1], parts[2], parts.slice(3).join(":")) : "";
}

// The ask a look's id says, where its session raised it as its want (LookWants.js's idOf:
// `want:`, its address, then its kind, an @ and since when), or "" where it says none.
function ofLook(id) {
    const parts = String(id ?? "").split(":");
    const asks = parts.slice(2).join(":");
    const cut = asks.indexOf("@");
    return parts.length > 2 && parts[0] === "want" && cut > 0
        ? keyOf(parts[1], asks.slice(0, cut), asks.slice(cut + 1)) : "";
}

// The address a look is its session's by: the one whose want it is, else the one whose
// presence said it, in capitals, or "" where it says neither.
function lookedBy(look) {
    return String(look?.want?.address ?? look?.address ?? "").toUpperCase();
}

// The asks For You gives a place, from its items as they stand before what he took out is
// taken off (`items`, Now.qml's forYouItems), each a session's ask by its row's name
// (`keys`). An approval that lays a look is drawn as that look, which may bear another
// instant than the ask, so each session with a look standing among his looks (`laid`,
// those waiting and to read) is held by its address alone (`looks`). With them those among
// the looks he answered (`answered`, the looks' history), by the ask each one's id says:
// one of those left his list by his own answer.
function drawn(items, laid, answered) {
    const keys = {};
    const looks = {};
    const names = (items ?? []).map(item => ofName(item?.is))
        .concat((answered ?? []).map(look => ofLook(look?.id)));
    for (const key of names) {
        if (key !== "") {
            keys[key] = true;
        }
    }
    for (const look of laid ?? []) {
        if (lookedBy(look) !== "") {
            looks[lookedBy(look)] = true;
        }
    }
    return { keys, looks };
}

// Those served that stand on no row.
function undrawn(asks, rows) {
    return asks.filter(key => {
        const [address, kind] = key.split(BETWEEN);
        return rows.keys[key] !== true && !(kind === "approval" && rows.looks[address] === true);
    });
}

// What is kept of each ask on no row, by its key, as `now` finds them: since when it has
// stood so and whether it was said. `said` are those that passed the bound at this
// weighing, each said once for as long as it stays off; one back on a row is let go, so
// off again it is counted from then. `due` is in how many milliseconds the next one not
// yet said passes the bound, or null where none waits, so one timer is set for then and
// nothing wakes while his list is whole. The bound and the clock are handed in.
function weighed(kept, missing, now, bound) {
    const next = {};
    const said = [];
    for (const key of missing) {
        const was = kept[key] ?? { since: now, said: false };
        const passed = !was.said && now - was.since >= bound;
        next[key] = passed ? { since: was.since, said: true } : was;
        if (passed) {
            said.push(key);
        }
    }
    const waits = Object.values(next).filter(one => !one.said)
        .map(one => one.since + bound - now);
    return { kept: next, said, due: waits.length > 0 ? Math.min(...waits) : null };
}

// The journal's line for one: its fixed words, then whose ask and of which kind. The
// address is the daemon's word, handed text, so `quoted` (Presented.js's, handed in since
// this file imports nothing) says it whole between quotes, as Now's lines say such.
function saidOf(key, quoted) {
    const [address, kind] = String(key).split(BETWEEN);
    return `${LEFT}${quoted(address)} (${ASKED.includes(kind) ? kind : "a want"})`;
}
