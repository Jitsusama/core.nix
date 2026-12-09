.pragma library

// What a place's row says, at home and wherever else it stands, as one
// rule (Joel, 2026-11-08 19:58: "i don't like how the title and values on
// the home screen differ from every other sub-menu"; VKCF3Z's ruling,
// 2a429f67): nothing after its name, as no other row says there (Joel,
// 2026-11-09: "they still have a lot more text right beside the title
// than most do"; VKCF3Z, dae7fb67); at its right, how it stands, as that
// row reads inside its parent; and what it holds, by its members' own
// names, in its drawer.

// Names as one line, as many whole as fit in `room` characters, ending on
// the last that fits with nothing after it (VKCF3Z, 2026-11-08: "no
// ellipsis anywhere"), as Now's rows say their parts.
function listed(cased, room) {
    let said = "";
    for (const name of cased) {
        const next = said === "" ? name : `${said}, ${name}`;
        if (next.length > room) {
            return said;
        }
        said = next;
    }
    return said;
}

// What a place's row says at its right: how it stands, where it says
// (Processor's "99% busy", Power's charge, how Agents' sessions stand);
// else its word for holding none, as Media's "none", while it holds
// nothing; else how many it holds, `counted`, which a place that only
// groups others (Machine, Network, Desktop) gives as "", since a count of
// menus tells Joel nothing (VKCF3Z, dae7fb67).
function side(stands, counted, none = "") {
    if (stands !== null && stands !== undefined && stands !== "") {
        return stands;
    }
    return none !== "" ? none : counted;
}

// The source of the place the head is in, of the steps `held`: the innermost
// step a place's own source made (`row.from`), a row stepped into inside a
// place keeping to that place. Read from the outermost step, a place walked
// to through a place that only groups others said nothing in the head of how
// it stood, since that step's row has no source: Receptors under Machine,
// Windows under Desktop (a council, 2026-12-09). Null at home and where no
// step held is a source's.
function entered(held) {
    const steps = Array.isArray(held) ? held : [];
    for (let at = steps.length - 1; at >= 0; at -= 1) {
        const from = steps[at]?.row?.from ?? null;
        if (from !== null) {
            return from;
        }
    }
    return null;
}

// A place's members as the run they are, joined by middle dots (VKCF3Z,
// 00ca9231: "Power · Bluetooth · Sound"). The drawer lays it
// as a run (`runs`), wrapping between two members with the dot going
// with the break, so no line ends or starts on one and Desk Light stays
// whole (VKCF3Z, 8e0712aa).
function run(names) {
    return names.map(String).join(" \u00b7 ");
}

// A place's drawer: its eyebrow saying it's a place, as Programs' says
// "program", and what it holds by its members' own names, in its own
// order, so one key shows what's inside without stepping in (VKCF3Z,
// dae7fb67, 00ca9231). A place holding things of one kind, Keyboard's
// keys or Programs' programs, says what they are in a sentence,
// `said.holding`, rather than naming each. Holding none, it says the
// place's own sentence for that, `said.empty`, as Windows' "No other
// windows.", so every row has a drawer giving a little more than its line
// (Joel, 2026-11-11 22:00; Y2YBTS, 641b64f8). Null where it holds nothing
// and has no such sentence, as a place not read yet.
function drawer(name, names, eyebrow, said = {}) {
    const holding = said.holding ?? "";
    if (holding !== "") {
        return { eyebrow, title: name, body: holding };
    }
    if (names.length > 0) {
        return { eyebrow, title: name, body: run(names), runs: true };
    }
    const empty = said.empty ?? "";
    return empty === "" ? null : { eyebrow, title: name, body: empty };
}

// What a row being read again says, at its right and below its name, as a
// reading not back yet says it (Displays' Room Light, Recent's rows).
const READING = "\u2026";

// Home's rows as the launcher kept them, still unfilled a second after an
// opening asked for them (Launcher.qml's keptUnfilled). Kept, they're drawn
// as they stood, sides and notes alike, and the fill replaces in place only
// what changed, since a mark shown for a frame or two and then put back is
// a flash (VKCF3Z, 2026-11-10). Held a second, a reading at a row's right
// could mislead, so it says it's being read; its note and name stay, and
// a row that said nothing there still says nothing.
function unfilled(rows) {
    return rows.map(row => {
        const stands = (row.side ?? "") !== "" || (row.sideItems ?? []).length > 0;
        return stands ? Object.assign({}, row, { side: READING, sideItems: [] }) : row;
    });
}
