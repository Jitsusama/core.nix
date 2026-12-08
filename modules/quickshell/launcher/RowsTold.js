// What a row says of itself where a place tells the launcher its rows
// changed (Provider.qml's changedTo), and a place's keeping of what its
// rows said. Apart from Provider.qml so a place with hundreds of rows that
// say the same while each is the row it was made as works out only a new
// row's line, and tells what changed without saying them all again, as
// Quests does: tests/rows-told.qml holds it.
.pragma library

// Between a line's parts, and between the rows' lines, as Provider.qml's
// says joins them.
const BETWEEN = "\u241f";
const AMONG = "\u241e";

// How many lines of rows that went are kept before they're let go.
const SLACK = 64;

// All a row shows but what it is: its key, name, verb, side, count, note,
// glyph and depth. A side that runs on by itself (`counts`, Launcher.qml)
// is said by the widest it reads until it grows a figure, since the
// launcher draws it afresh, so only its growing changes what the row says.
function rest(row) {
    const side = typeof row.counts === "function" ? row.sideWidest ?? "" : row.side ?? "";
    return [row.key ?? "", row.name ?? "", row.verb ?? "", side, row.count ?? "",
        row.note ?? "", row.glyph ?? "", row.depth ?? 0].join(BETWEEN);
}

// A row's own line: what it is, `is` where it was read already, then the
// rest.
function own(row, is = row.is ?? "") {
    return `${is}${BETWEEN}${rest(row)}`;
}

// Nothing told yet: no rows, no lines, and none kept. What's told is
// `{ rows, lines, by, count, worked, changed }`: the rows told and each
// one's line, the lines kept by their rows' keys and how many keys that
// is, how many lines this telling worked out, and whether it said
// anything the telling before didn't.
function none() {
    return { rows: [], lines: [], by: Object.create(null), count: 0, worked: 0, changed: false };
}

// What `row` says, kept in `telling` by its key: its line as kept while
// it's the very row and is what it was, which is read at each telling
// since it's read as it's asked and moves by itself; worked out afresh
// otherwise, as for a row made again under its key, which is another row.
// Whether a line was worked out is said back.
function kept(telling, row) {
    const is = row.is ?? "";
    const was = telling.by[row.key];
    if (was !== undefined && was.row === row && was.is === is) {
        return false;
    }
    if (was === undefined) {
        telling.count += 1;
    }
    telling.by[row.key] = { row, is, line: own(row, is) };
    telling.worked += 1;
    return true;
}

// Whether two lists of lines read the same, each in its place.
function alike(lines, others) {
    return lines.length === others.length && lines.every((one, at) => one === others[at]);
}

// `rows` told after `was`, whose kept lines it takes over: each row's line
// read from what's kept, so a telling of the same rows works none out,
// and `changed` only where a line, or which row stands where, differs
// from the telling before. The lines of rows that went are let go once
// `slack` more are kept than there are rows.
function told(was, rows, slack = SLACK) {
    const now = { rows, lines: [], by: was.by, count: was.count, worked: 0, changed: false };
    let moved = rows.length !== was.rows.length;
    for (let at = 0; at < rows.length; at += 1) {
        const row = rows[at];
        const wrote = kept(now, row);
        moved = moved || wrote || was.rows[at] !== row;
        now.lines.push(now.by[row.key].line);
    }
    now.changed = moved && !alike(now.lines, was.lines);
    return now.count > rows.length + slack ? pruned(now) : now;
}

// What's told with only its own rows' lines kept.
function pruned(telling) {
    const by = Object.create(null);
    let count = 0;
    for (const row of telling.rows) {
        const was = telling.by[row.key];
        if (by[row.key] === undefined && was.row === row) {
            by[row.key] = was;
            count += 1;
        }
    }
    return Object.assign({}, telling, { by, count });
}

// The rows' lines as one, as Provider.qml's changedTo compares them.
function whole(telling) {
    return telling.lines.join(AMONG);
}

// Each line by its row's key, the first row's where two share one, as
// Provider.qml's changedTo keeps them.
function byKey(telling) {
    const by = Object.create(null);
    telling.rows.forEach((row, at) => {
        const key = row.key ?? "";
        if (!(key in by)) {
            by[key] = telling.lines[at];
        }
    });
    return by;
}
