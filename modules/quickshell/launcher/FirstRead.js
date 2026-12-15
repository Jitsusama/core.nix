// How a served row's side waits for its first figure of a watch. A daemon
// that reads something as its place is watched answers that watch at once
// with the unread mark at the row's side and the figure a moment later:
// Health's top row said the mark and then its counts 15 to 29 ms on at
// every opening of Agents, a blink of a frame or two each time (read at
// home, 2026-12-15). Drawn here, the mark waits: for a moment after a
// watch's first answer a row keeps the side it last drew, or none where
// it drew none, and the figure that comes inside that moment is drawn as
// if it were first. Only the unread mark waits, and only until the row's
// first figure of the watch: one that goes unread later says so at once,
// and a mark still standing once the moment has passed is drawn then, so
// a figure from an earlier watch never outlives it (B3QV1X, 2026-12-15).
// What the row draws with its side waits with it: the daemon serves a row
// it hasn't read under another mark, muted and with no graph, so with the
// side alone held Health's mark, colour and strip still went and came
// back with the figure. Its acts never wait: a press does what the
// daemon serves now.
// Apart from ReadyRows.qml, which reads it as a row's side is made, so
// tests/ready-rows.qml holds it in Qt's own engine with a clock it steps.
.pragma library

// What a side says of a figure not read yet, as every daemon serves it.
const UNREAD = "\u2026";

// How long after a watch's first answer an unread side waits for its
// figure, in milliseconds: four times the longest wait read at home (29
// ms), and short of what reads as the row being slow to say anything.
const WAITS = 120;

// A place's rows as nothing has watched them yet: `from` is when the
// watch now standing first answered, null until it has; `figured` the rows
// that have drawn a side of this watch's that wasn't the mark, by key; and
// `last` what each row last drew, `{ items, parts }`, by key, whatever
// watch it was of. Each is kept as the place holds it and never changed
// here, since a place makes a record anew rather than changing one held.
function unwatched() {
    return { from: null, figured: {}, last: {} };
}

// A watch begun, at an opening or a step in: none of its answers heard
// and no row figured by it. What each row last drew stands, since it is
// what the screen shows until the watch answers.
function begun(rows) {
    rows.from = null;
    rows.figured = {};
}

// An answer of the watch heard at `now`, a time on a clock that only goes
// forward: the first is what the wait runs from.
function heard(rows, now) {
    if (rows.from === null) {
        rows.from = now;
    }
}

// Whether a side's items say only that a figure isn't read.
function unread(items) {
    return items.length > 0 && items.every(one => one.said === UNREAD);
}

// The parts of a row's look its place may give it over those served.
const GIVEN = ["glyph", "hue", "note", "graph"];

// What a served row draws with its side, which waits with it: its mark,
// its hue, its graph and its note, each as served, and as `own` those of
// them its place gives it in `fields`, as Firmware gives a row with no
// hue the machine's.
function partsOf(row, fields) {
    const own = {};
    for (const part of GIVEN) {
        if (fields?.[part] !== undefined) {
            own[part] = fields[part];
        }
    }
    return { glyph: row.glyph, hue: row.hue, graph: row.graph, note: row.note, own };
}

// What a waiting row wears over the `fields` its place gives it now,
// `worn` being the parts it keeps made ready to draw and `own` those its
// place gave it as it last drew: each part given then as it was given,
// and each given only now as kept, so that none follows the row served
// unread through what its place makes of that row.
function over(worn, own, fields) {
    const kept = {};
    for (const part of GIVEN) {
        if (own[part] !== undefined) {
            kept[part] = own[part];
        } else if (fields?.[part] !== undefined) {
            kept[part] = worn[part];
        }
    }
    return kept;
}

// What the row of `key` draws at `now`, served `{ items, parts }`, its
// side and what it's served to draw with it: `{ items, parts, wait }`,
// `wait` how long until it should be made again, or 0 where what is drawn
// stands. A row that waits draws what it last drew whole, a row that drew
// no side drawing none, or as served with no side where it wasn't drawn
// before. Before the watch has answered, a row is drawn as it's held.
function drawn(rows, key, served, now) {
    const waits = rows.from !== null && unread(served.items) && rows.figured[key] !== true
        ? rows.from + WAITS - now : 0;
    if (waits > 0) {
        const last = rows.last[key] ?? { items: [], parts: served.parts };
        return { items: last.items, parts: last.parts, wait: waits };
    }
    if (rows.from !== null && !unread(served.items)) {
        rows.figured[key] = true;
    }
    rows.last[key] = served;
    return { items: served.items, parts: served.parts, wait: 0 };
}

// The row of `key` gone from its place: nothing of it is kept.
function gone(rows, key) {
    delete rows.figured[key];
    delete rows.last[key];
}
