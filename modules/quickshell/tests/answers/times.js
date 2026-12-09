// The cases of times for the launcher's answers, which ../answers.qml runs
// with every other place's; its opening comment says how.
.import "common.js" as Common
.import "../Zones.js" as Zones

// What's typed, when (in UTC), and the time there, from the zones
// zones.py built, told against Toronto.
const times = [
    ["time in tokyo", "2026-01-15T12:00", "21:00"],
    ["london time", "2026-01-15T12:00", "12:00"],
    ["london time", "2026-07-15T12:00", "13:00"],
    ["time in the uk", "2026-07-15T12:00", "13:00"],
    ["time", "2026-01-15T12:00", "07:00"],
    ["time", "2026-07-15T12:00", "08:00"],
    ["what time is it in india?", "2026-01-15T12:00", "17:30"],
    ["kathmandu time", "2026-01-15T12:00", "17:45"],
    ["time in New York", "2026-01-15T12:00", "07:00"],
    ["pst time", "2026-01-15T12:00", "04:00"],
    ["time in south korea", "2026-01-15T12:00", "21:00"],
    ["time in utc", "2026-01-15T12:00", "12:00"],
    ["time in auckland", "2026-01-15T12:00", "01:00"],
    // Toronto's clocks go forward at 02:00 on 8 March 2026, 07:00 UTC.
    ["time", "2026-03-08T06:59", "01:59"],
    ["time", "2026-03-08T07:00", "03:00"]
];

const notTimes = ["bedtime", "uptime", "timer", "bed time", "kitty",
    "time out"];

// Words naming a member every object has, as a lookup's reply, the machine's
// record or a person's could name a zone by: every one the engine's own
// objects hold, so a guard that knew only some by name fails, the three
// written out asked whatever the engine lists.
const written = ["constructor", "toString", "__proto__"];
const members = written.concat(Object.getOwnPropertyNames(Object.prototype)
    .filter(name => !written.includes(name)));

// A table made plain, as each shell's empty table once was, holding Tokyo's
// zone as its own.
function plainOf(zones) {
    return { zones: { "Asia/Tokyo": zones.zones["Asia/Tokyo"] }, named: {} };
}

// The tables Zones.js makes: the one zones.py's lines make and the empty one
// made of no lines, which both shells start from.
function madeOf(zones) {
    return [["zones.py's", zones], ["the empty", Zones.prepare("")]];
}

// The tables a zone is read from: those made, and the plain one.
function tablesOf(zones) {
    return madeOf(zones).concat([["a plain", plainOf(zones)]]);
}

// A word naming a member every object has is no zone, whatever table it's read
// from: the one zones.py's lines make, the empty one made of no lines, and one
// made plain, as each shell's empty table once was, where the read gave Object
// itself and telling its time threw. A zone a table holds as its own is found,
// a plain one's too. The names are held to have no such member either, which
// what's typed is read by; typed, such a word was a place to look up whatever
// the table, so no answer tells that apart. And each made table's zones and
// names are held to have none, read bare as the cases here and Zones.js's own
// comment have them: the guard in the read took that making's only case with
// it, and the empty one, which both shells start from, was asked by none (a
// council, 2026-12-09). The engine's own list is held to give more than the
// three written, since with none added every case here asked those three
// alone and passed.
function memberNames(failures, zones) {
    const quoted = Common.quoted;
    const tokyo = zones.zones["Asia/Tokyo"];
    const tables = tablesOf(zones);
    for (const [which, table] of tables) {
        const found = members.filter(word => Zones.zoneOf(table, word) !== null);
        if (found.length > 0) {
            failures.push(`${which} table gave a zone for ${quoted(found)}`);
        }
    }
    if (Zones.zoneOf(zones, "Asia/Tokyo") !== tokyo || tokyo?.id !== "Asia/Tokyo") {
        failures.push(`Tokyo's zone read as ${quoted(Zones.zoneOf(zones, "Asia/Tokyo"))}`);
    }
    if (Zones.zoneOf(plainOf(zones), "Asia/Tokyo") !== tokyo) {
        failures.push("a plain table's own zone wasn't found");
    }
    for (const [which, table] of madeOf(zones)) {
        const bare = members.filter(word => table.zones[word] !== undefined
            || table.named[word] !== undefined);
        if (bare.length > 0) {
            failures.push(`${which} table's zones or names, read bare, held ${quoted(bare)}`);
        }
    }
    if (members.length <= written.length) {
        failures.push(`the engine listed no member beyond ${quoted(written)}`);
    }
    return 5 + tables.length;
}

// The time here as "time" tells it over `table`, the machine's record naming
// `here` as its zone and its offset five hours behind UTC: the headline and
// each row's part and text. A throw is said with where it threw, as the
// case's failure, so the cases after it are still asked.
function toldHere(table, here) {
    const quoted = Common.quoted;
    const at = Common.at;
    try {
        const got = Zones.answer("time", table, at("2026-01-15T12:00"), here, -300);
        return quoted([got?.headline].concat(got?.rows?.map(row => [row.part, row.text])));
    } catch (error) {
        return `a throw, ${Common.thrownAs(error)}`;
    }
}

// With no zone known here, the machine's record naming none or naming a member
// every object has, the time is told by the machine's own offset: five hours
// behind UTC it's 07:00 at noon there, the same day, no time apart, and no zone
// named. A read giving Object for such a name threw telling it. Asked of each
// table, the plain one among them: over the made one alone the answer's own
// read of the machine's zone, put back bare, passed, a table with no prototype
// giving none for such a name whatever reads it (a council, 2026-12-09).
function noZoneHere(failures, zones) {
    const quoted = Common.quoted;
    const wanted = quoted(["07:00", ["day", "Thursday 15 January"], ["apart", "the same time"]]);
    const heres = ["", null].concat(members);
    const tables = tablesOf(zones);
    for (const [which, table] of tables) {
        for (const here of heres) {
            const told = toldHere(table, here);
            if (told !== wanted) {
                failures.push(`"time" over ${which} table with the machine's zone`
                    + ` ${quoted(here)} gave ${told}`);
            }
        }
    }
    return heres.length * tables.length;
}

// And a zone the table holds as its own is found for the machine's record, a
// plain table's too: Tokyo's time and zone are told the same over the plain
// table as over the made one. The cases above ask a plain table only for what
// it mustn't find, so an answer's read that found nothing in one passed them
// all (a council, 2026-12-09).
function zoneHere(failures, zones) {
    const wanted = toldHere(zones, "Asia/Tokyo");
    const told = toldHere(plainOf(zones), "Asia/Tokyo");
    if (told !== wanted || !wanted.startsWith('["21:00",') || !wanted.includes("Asia/Tokyo")) {
        failures.push(`"time" with the machine's zone Tokyo gave ${told} over a plain table`
            + ` and ${wanted} over zones.py's`);
    }
    return 1;
}

// An id that is no string names no zone, whatever table it's read from: a
// lookup's reply is a server's own, and a list of one zone's name read as that
// zone, an object giving no string threw as the read made it a key. A throw is
// said as the case's failure.
function oddIds(failures, zones) {
    const ids = [["a list of one zone's name", ["Asia/Tokyo"]],
        ["an object that gives no string", { toString: 0, valueOf: 0 }],
        ["an object that says a zone's name", { toString: () => "Asia/Tokyo" }],
        ["a number", 5], ["true", true], ["null", null], ["nothing", undefined],
        ["the empty string", ""]];
    const tables = tablesOf(zones);
    for (const [which, table] of tables) {
        for (const [what, id] of ids) {
            let read = "";
            try {
                read = Zones.zoneOf(table, id) === null ? "" : "a zone";
            } catch (error) {
                read = `a throw, ${error}`;
            }
            if (read !== "") {
                failures.push(`${which} table read for ${what} gave ${read}`);
            }
        }
    }
    return ids.length * tables.length;
}

// A list that won't read as zones.py's lines makes the empty table and says
// the throw's kind, the lines read before the one that wouldn't kept by
// nobody; one that reads, and no list at all, say nothing.
function unreadLists(failures, zones) {
    const quoted = Common.quoted;
    const tokyo = zones.zones["Asia/Tokyo"];
    const line = JSON.stringify([tokyo.id, tokyo.names, tokyo.changes]);
    const lists = [["", "", 0], [line, "", 1], [`${line}\n`, "", 1],
        [`${line}\n{not json`, "SyntaxError", 0], [`${line}\n[1]`, "TypeError", 0],
        [`${line}\n{}`, "TypeError", 0], [`${line}\nnull`, "TypeError", 0]];
    for (const [text, unread, held] of lists) {
        const list = Zones.tableOf(text);
        const got = [list.unread, Object.keys(list.table.zones).length,
            Object.keys(list.table.named).length > 0];
        if (quoted(got) !== quoted([unread, held, held > 0])) {
            failures.push(`the list ${quoted(text.slice(line.length))} after Tokyo's line`
                + ` read as ${quoted(got)}, not ${quoted([unread, held, held > 0])}`);
        }
    }
    const member = Zones.zoneOf(Zones.tableOf("{not json").table, "constructor");
    if (member !== null) {
        failures.push("the table left by a list that won't read gave a zone for a member");
    }
    return lists.length + 1;
}

function run(failures, fromRoot) {
    let asked = 0;
    const quoted = Common.quoted;
    const at = Common.at;
    const read = new XMLHttpRequest();
    read.open("GET", fromRoot.url("zones.jsonl"), false);
    read.send();
    const zones = Zones.prepare(read.responseText);
    for (const [typed, when, time] of times) {
        asked++;
        const got = Zones.answer(typed, zones, at(when), "America/Toronto", 0);
        if (!got || got.headline !== time) {
            failures.push(`"${typed}" at ${when} said ${quoted(got?.headline)}, `
                + `not "${time}"`);
        }
    }
    for (const typed of notTimes) {
        asked++;
        const got = Zones.answer(typed, zones, at("2026-01-15T12:00"), "America/Toronto", 0);
        if (got) {
            failures.push(`"${typed}" told ${quoted(got)}, but nothing should`);
        }
    }
    // The day of the year, in a zone with summer time (the check runs
    // in Toronto's): either side of the spring change, and the last.
    for (const [year, month, date, day] of [[2026, 0, 1, 1], [2026, 2, 7, 66],
            [2026, 2, 9, 68], [2026, 9, 22, 295], [2024, 11, 31, 366]]) {
        asked++;
        const got = Zones.dayOfYear(new Date(year, month, date));
        if (got !== day) {
            failures.push(`${year}-${month + 1}-${date} was day ${got}, not ${day}`);
        }
    }
    const told = Zones.answer("time in auckland", zones, at("2026-01-15T12:00"),
        "America/Toronto", 0);
    asked++;
    // Each row a part, its value, then its note.
    const lines = answer => answer.rows.map(r => [r.part, r.text, r.note].filter(s => s)
        .join(" "));
    if (!told || quoted(lines(told)) !== quoted(["day Friday 16 January tomorrow",
            "apart 18 h ahead", "zone Pacific/Auckland NZDT, UTC+13"])) {
        failures.push(`"time in auckland" gave the rows ${quoted(told?.rows)}`);
    }
    // Here, the day needs no "today", and UTC is said once.
    const cases = [
        ["time", ["day Thursday 15 January", "zone America/Toronto EST, UTC\u22125"]],
        ["time in utc", ["day Thursday 15 January today", "apart 5 h ahead", "zone UTC"]],
        ["time in kathmandu", ["day Thursday 15 January today", "apart 10 h 45 min ahead",
            "zone Asia/Kathmandu UTC+5:45"]]
    ];
    for (const [typed, expected] of cases) {
        asked++;
        const got = Zones.answer(typed, zones, at("2026-01-15T12:00"), "America/Toronto", 0);
        if (!got || quoted(lines(got)) !== quoted(expected)) {
            failures.push(`"${typed}" gave the rows ${quoted(got && lines(got))}`);
        }
    }
    asked++;
    const away = Zones.answer("time in narnia", zones, at("2026-01-15T12:00"),
        "America/Toronto", 0);
    if (away?.unknown !== "narnia") {
        failures.push(`"time in narnia" gave ${quoted(away)}, not a place to look up`);
    }
    asked++;
    const change = Zones.nextChange(zones.zones["America/Toronto"],
        at("2026-11-04T22:00") / 1000);
    if (!change || new Date(change.when).toISOString() !== "2027-03-14T07:00:00.000Z"
        || change.abbreviation !== "EDT" || change.minutes !== -240) {
        failures.push(`Toronto next changed at ${quoted(change)}`);
    }
    return asked + twoChanges(failures, zones) + memberNames(failures, zones)
        + noZoneHere(failures, zones) + zoneHere(failures, zones) + oddIds(failures, zones)
        + unreadLists(failures, zones);
}

// A zone's next two changes as its drawer says them, at fixed moments so
// no case depends on the day it runs: one a year ahead, a southern zone's
// order, a zone with none, and one past whose next change the years kept
// hold no more. That last case's year is zones.nix's last, 2045, which
// time.json's "none before 2046" and part-names.qml's asZoneDrawn name
// too: move all four together.
function twoChanges(failures, zones) {
    const quoted = Common.quoted;
    const at = Common.at;
    const iso = change => change && change.when !== null
        ? new Date(change.when).toISOString() : null;
    const turns = change => change ? change.note : null;
    const cases = [
        ["America/Toronto", "2026-11-04T22:00", "2027-03-14T07:00:00.000Z",
            "2027-11-07T06:00:00.000Z", "EDT, UTC\u22124", "EST, UTC\u22125"],
        ["Australia/Sydney", "2026-01-15T12:00", "2026-04-04T16:00:00.000Z",
            "2026-10-03T16:00:00.000Z", "AEST, UTC+10", "AEDT, UTC+11"],
        // Tokyo never changes: Next Change says so, and After That is left
        // out, so it reads as a zone with no changes rather than one more.
        ["Asia/Tokyo", "2026-01-15T12:00", null, "left out", "", "left out"],
        // Past the last change kept, After That says the years end.
        ["America/Toronto", "2045-04-01T12:00", "2045-11-05T06:00:00.000Z", null,
            "EST, UTC\u22125", ""],
        // A zone tzdata names by offset alone says the offset once.
        ["America/Santiago", "2026-01-15T12:00", "2026-04-05T03:00:00.000Z",
            "2026-09-06T04:00:00.000Z", "UTC\u22124", "UTC\u22123"]
    ];
    for (const [id, when, next, after, nextTurns, afterTurns] of cases) {
        const said = Zones.changesSaid(Zones.nextTwo(zones.zones[id], at(when) / 1000));
        const gone = said.after === null ? "left out" : null;
        const got = [iso(said.next), gone ?? iso(said.after), turns(said.next),
            gone ?? turns(said.after)];
        if (JSON.stringify(got) !== JSON.stringify([next, after, nextTurns, afterTurns])) {
            failures.push(`${id}'s two changes from ${when} were ${quoted(got)}`);
        }
    }
    return cases.length;
}
